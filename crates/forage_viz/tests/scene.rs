//! Pure helpers of the scene: camera framing, pheromone pixels, ant triangles.

use bevy::prelude::*;
use forage_viz::config::{PanelSide, UiConfig, UiStyle};
use forage_viz::scene::{ant_triangle, fit_world, pheromone_pixel, FieldColors};

fn panel(side: PanelSide, width: f32) -> UiConfig {
    UiConfig {
        panel_side: side,
        panel_width: width,
        style: UiStyle {
            corner_radius: 0.0,
            item_spacing: 0.0,
        },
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
