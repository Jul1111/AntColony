//! Pure helpers of the scene: camera framing, pheromone pixels, ant triangles.

use bevy::prelude::*;
use forage_viz::config::{AppConfig, PanelSide, UiConfig};
use forage_viz::scene::{ant_triangle, fit_world, pheromone_pixel, FieldColors};

fn panel(side: PanelSide, width: f32) -> UiConfig {
    UiConfig {
        panel_side: side,
        panel_width: width,
        ..AppConfig::embedded().unwrap().ui
    }
}

#[test]
fn world_fits_the_free_area() {
    // 1000×600 window, 200 px panel on the right: free area 800×600, 50 px margin → 700×500.
    let world = Vec2::new(1400.0, 500.0);
    let (translation, scale) = fit_world(
        Vec2::new(1000.0, 600.0),
        &panel(PanelSide::Right, 200.0),
        50.0,
        world,
    );
    assert_eq!(scale, 2.0, "width is the limiting side");
    // The world centre must appear 100 px left of the window centre.
    assert_eq!(translation, Vec2::new(700.0 + 100.0 * scale, 250.0));
    let (left, _) = fit_world(
        Vec2::new(1000.0, 600.0),
        &panel(PanelSide::Left, 200.0),
        50.0,
        world,
    );
    assert_eq!(left, Vec2::new(700.0 - 100.0 * scale, 250.0));
}

#[test]
fn tiny_window_does_not_produce_invalid_scale() {
    let (translation, scale) = fit_world(
        Vec2::new(100.0, 50.0),
        &panel(PanelSide::Right, 320.0),
        24.0,
        Vec2::new(800.0, 500.0),
    );
    assert!(scale.is_finite() && scale > 0.0);
    assert!(translation.is_finite());
}

fn colors() -> FieldColors {
    FieldColors {
        home: LinearRgba::BLUE,
        food: LinearRgba::GREEN,
        intensity: 0.5,
    }
}

#[test]
fn empty_cell_is_transparent() {
    assert_eq!(pheromone_pixel(0.0, 0.0, &colors()), [0, 0, 0, 0]);
}

#[test]
fn saturated_fields_are_opaque_and_keep_their_hue() {
    assert_eq!(pheromone_pixel(2.0, 0.0, &colors()), [0, 0, 255, 255]);
    assert_eq!(pheromone_pixel(0.0, 0.5, &colors()), [0, 255, 0, 255]);
    let mixed = pheromone_pixel(0.5, 0.5, &colors());
    assert_eq!(mixed[3], 255);
    assert_eq!(mixed[0], 0);
    assert_eq!(mixed[1], mixed[2], "equal levels mix equally");
}

#[test]
fn opacity_follows_the_stronger_field() {
    let weak = pheromone_pixel(0.1, 0.0, &colors())[3];
    let strong = pheromone_pixel(0.4, 0.0, &colors())[3];
    assert!(0 < weak && weak < strong && strong < 255);
}

#[test]
fn ant_triangle_points_along_its_heading() {
    let [tip, left, right] = ant_triangle(Vec2::new(10.0, 10.0), 0.0, 4.0, 2.0);
    assert_eq!(tip, Vec2::new(12.0, 10.0));
    assert_eq!(left, Vec2::new(8.0, 11.0));
    assert_eq!(right, Vec2::new(8.0, 9.0));
    let [tip, ..] = ant_triangle(Vec2::ZERO, std::f32::consts::FRAC_PI_2, 4.0, 2.0);
    assert!(tip.abs_diff_eq(Vec2::new(0.0, 2.0), 1e-6));
}

#[test]
fn translucent_color_caps_the_opacity() {
    let colors = FieldColors {
        home: LinearRgba::BLUE.with_alpha(0.4),
        ..colors()
    };
    assert_eq!(pheromone_pixel(2.0, 0.0, &colors)[3], 102);
    assert_eq!(
        pheromone_pixel(2.0, 2.0, &colors)[3],
        255,
        "food stays opaque"
    );
}

mod glow {
    use bevy::prelude::*;
    use forage_core::Grid;
    use forage_viz::config::AppConfig;
    use forage_viz::scene::{background, hexagon, honeycomb, wall_distance, wall_pixel, Shapes};

    fn walls(width: usize, height: usize, blocked: impl Fn(usize, usize) -> bool) -> Grid<bool> {
        let mut grid = Grid::covering(Vec2::new(width as f32, height as f32), 1.0, false);
        for y in 0..height {
            for x in 0..width {
                *grid.get_mut(x, y) = blocked(x, y);
            }
        }
        grid
    }

    #[test]
    fn wall_distance_is_signed_and_grows_away_from_the_edge() {
        // Left half (x < 5) is a wall.
        let grid = walls(10, 3, |x, _| x < 5);
        let d = wall_distance(&grid);
        let at = |x: usize| d[10 + x];
        assert_eq!(at(4), 0.5, "edge cell inside");
        assert_eq!(at(5), -0.5, "edge cell outside");
        assert!(at(0) > at(2) && at(2) > at(4), "deeper inside is larger");
        assert!(at(9) < at(7) && at(7) < at(5), "farther outside is smaller");
    }

    #[test]
    fn wall_distance_without_walls_is_all_outside() {
        let d = wall_distance(&walls(4, 4, |_, _| false));
        assert!(d.iter().all(|&v| v < 0.0));
    }

    #[test]
    fn wall_rim_is_opaque_and_far_outside_is_transparent() {
        let render = AppConfig::embedded().unwrap().render;
        let color = LinearRgba::WHITE;
        assert_eq!(wall_pixel(0.0, color, &render, 1.0)[3], 255, "rim");
        assert_eq!(
            wall_pixel(-render.wall_glow_width - 1.0, color, &render, 1.0)[3],
            0
        );
        assert!(wall_pixel(-0.8, color, &render, 1.0)[3] > 0, "halo outside");
        assert_eq!(
            wall_pixel(-0.8, color, &render, 0.0)[3],
            0,
            "no halo without glow"
        );
        assert!(wall_pixel(3.0, color, &render, 1.0)[3] > 0, "body inside");
    }

    #[test]
    fn honeycomb_fits_the_disc_and_starts_at_the_centre() {
        let cells = honeycomb(20.0, 2.6);
        assert_eq!(cells[0], Vec2::ZERO);
        assert!(cells.len() > 10);
        assert!(cells.iter().all(|c| c.length() + 2.6 <= 20.0));
        assert!(cells.windows(2).all(|w| w[0].length() <= w[1].length()));
    }

    #[test]
    fn hexagon_corners_are_on_the_circumcircle() {
        for corner in hexagon(Vec2::new(3.0, 4.0), 2.0, 0.7) {
            assert!(((corner - Vec2::new(3.0, 4.0)).length() - 2.0).abs() < 1e-5);
        }
    }

    #[test]
    fn shapes_produce_whole_triangles() {
        let mut shapes = Shapes::default();
        shapes.polygon(&hexagon(Vec2::ZERO, 1.0, 0.0), LinearRgba::WHITE);
        assert_eq!(shapes.triangles(), 4);
        shapes.ring(Vec2::ZERO, 5.0, 1.0, LinearRgba::WHITE);
        shapes.halo(Vec2::ZERO, 5.0, LinearRgba::WHITE);
        assert_eq!(shapes.positions.len() % 3, 0);
        assert_eq!(shapes.positions.len(), shapes.colors.len());
    }

    #[test]
    fn background_lightness_follows_the_grey_level() {
        let tint = Color::srgb_u8(0x5A, 0x62, 0x73);
        let dark = Hsla::from(background(tint, 0.0));
        let light = Hsla::from(background(tint, 100.0));
        assert!((dark.lightness - 0.12).abs() < 1e-4);
        assert!((light.lightness - 0.34).abs() < 1e-4);
        assert!(light.saturation <= 0.35 * 0.4 + 1e-4, "stays grey");
    }
}
