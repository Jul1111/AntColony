//! Pure helpers of the scene: camera framing, pheromone pixels, ant triangles.

use bevy::prelude::*;
use forage_viz::scene::{fit_world, trail_pixel};

#[test]
fn world_fits_the_window() {
    // 1000×600 window with a 50 px margin: 900×500 for the world.
    let world = Vec2::new(1800.0, 500.0);
    let (translation, scale) = fit_world(Vec2::new(1000.0, 600.0), 50.0, world);
    assert_eq!(scale, 2.0, "width is the limiting side");
    assert_eq!(translation, world / 2.0);
}

#[test]
fn tiny_window_does_not_produce_invalid_scale() {
    let (translation, scale) = fit_world(Vec2::new(100.0, 50.0), 64.0, Vec2::new(800.0, 500.0));
    assert!(scale.is_finite() && scale > 0.0);
    assert!(translation.is_finite());
}

#[test]
fn trail_gets_opaque_with_its_level() {
    assert_eq!(trail_pixel(0.0, LinearRgba::GREEN, 7.0), [0; 4]);
    let opacity = |level| trail_pixel(level, LinearRgba::GREEN, 7.0)[3];
    assert_eq!(trail_pixel(7.0, LinearRgba::GREEN, 7.0), [0, 255, 0, 161]);
    assert!(0 < opacity(1.0) && opacity(1.0) < opacity(7.0));
    assert!(opacity(7.0) < opacity(20.0));
    assert_eq!(opacity(1000.0), 255);
    let half = LinearRgba::GREEN.with_alpha(0.5);
    assert_eq!(trail_pixel(1000.0, half, 7.0)[3], 128);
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

mod sprites {
    use bevy::prelude::*;
    use forage_viz::scene::{
        ant_atlas, ant_quad, frame_uv, quad_side, walk_frame, AntColors, FRAMES, ROWS,
    };

    fn colors(glow: f32) -> AntColors {
        AntColors {
            body: Srgba::WHITE,
            crumb: Srgba::rgb(1.0, 0.5, 0.0),
            glow,
        }
    }

    /// Pixel at (`x`, `y`) of the base level.
    fn pixel(image: &Image, x: usize, y: usize) -> [u8; 4] {
        let width = image.width() as usize;
        let at = (y * width + x) * 4;
        image.data.as_ref().unwrap()[at..at + 4].try_into().unwrap()
    }

    #[test]
    fn atlas_has_every_frame_and_mipmaps() {
        let image = ant_atlas(colors(0.5), 64);
        assert_eq!(image.width() as usize, 64 * FRAMES);
        assert_eq!(image.height() as usize, 64 * ROWS);
        // 64, 32, 16, 8, 4 pixels per frame.
        assert_eq!(image.texture_descriptor.mip_level_count, 5);
        let base = 64 * FRAMES * 64 * ROWS * 4;
        let total: usize = (0..5).map(|l| base >> (2 * l)).sum();
        assert_eq!(image.data.as_ref().unwrap().len(), total);
    }

    #[test]
    fn frames_show_an_ant_in_the_middle_and_nothing_in_the_corners() {
        let image = ant_atlas(colors(0.0), 64);
        for frame in 0..FRAMES {
            let (ox, oy) = (frame * 64, 0);
            assert_eq!(
                pixel(&image, ox + 26, oy + 32)[3],
                255,
                "thorax of frame {frame}"
            );
            assert_eq!(
                pixel(&image, ox + 1, oy + 1)[3],
                0,
                "corner of frame {frame}"
            );
        }
    }

    #[test]
    fn only_the_carrying_row_has_a_crumb() {
        let image = ant_atlas(colors(0.0), 64);
        // Crumb centre: x = 15.5 sprite units right of the centre, 64/48 px per unit.
        let x = 32 + (15.5 * 64.0 / 48.0) as usize;
        let crumb = pixel(&image, x, 64 + 32);
        assert_eq!(crumb[3], 255);
        assert!(crumb[1] < 200 && crumb[0] > 240, "crumb color: {crumb:?}");
        assert!(pixel(&image, x, 32)[3] < 255, "plain row has no crumb");
    }

    #[test]
    fn halo_follows_glow() {
        let dim = ant_atlas(colors(0.0), 64);
        let bright = ant_atlas(colors(1.0), 64);
        // Just outside the abdomen (x = -9 ± 7 units, y = 0), off the legs.
        let (x, y) = (32 - (17.5 * 64.0 / 48.0) as usize, 32);
        assert_eq!(
            dim.data.as_ref().unwrap().len(),
            bright.data.as_ref().unwrap().len()
        );
        assert!(pixel(&bright, x, y)[3] > pixel(&dim, x, y)[3]);
    }

    #[test]
    fn walk_frames_cycle_and_differ_between_ants() {
        let frames: Vec<usize> = (0..60)
            .map(|i| walk_frame(f64::from(i) * 0.08, 0))
            .collect();
        assert!(frames.iter().all(|&f| f < FRAMES));
        assert!(
            (0..FRAMES).all(|f| frames.contains(&f)),
            "every frame is used"
        );
        let at_start: Vec<usize> = (0..12).map(|i| walk_frame(0.0, i)).collect();
        assert!(
            at_start.windows(2).any(|w| w[0] != w[1]),
            "ants are out of step"
        );
        assert_eq!(walk_frame(3.0, 4), walk_frame(4.0, 4), "whole cycles");
    }

    #[test]
    fn quad_is_centred_and_rotated() {
        let side = quad_side(5.0);
        assert!(side > 5.0, "the frame is larger than the body");
        let corners = ant_quad(Vec2::new(10.0, 20.0), std::f32::consts::FRAC_PI_2, side);
        let centre = corners.iter().copied().sum::<Vec2>() / 4.0;
        assert!((centre - Vec2::new(10.0, 20.0)).length() < 1e-4);
        // Pointing up: the right edge of the sprite (x+) is on top.
        assert!(corners[1].y > 20.0 && corners[2].y > 20.0);
    }

    #[test]
    fn uv_rects_tile_the_atlas() {
        let (min, max) = frame_uv(FRAMES - 1, ROWS - 1);
        assert!((max - Vec2::ONE).length() < 1e-6);
        let (min0, _) = frame_uv(0, 0);
        assert_eq!(min0, Vec2::ZERO);
        assert!(min.x > 0.8 && min.y == 0.5);
    }
}

#[test]
fn it_is_dark_only_at_night() {
    let render = forage_viz::config::AppConfig::embedded().unwrap().render;
    let dark = |hour| forage_viz::scene::darkness(hour, &render);
    for hour in [render.sunrise, 12.0, render.sunset] {
        assert_eq!(dark(hour), 0.0, "{hour}");
    }
    assert_eq!(dark(0.0), 1.0);
    assert_eq!(dark(23.9), 1.0);
    for hour in [
        render.sunset + render.twilight / 2.0,
        render.sunrise - render.twilight / 2.0,
    ] {
        assert!((dark(hour) - 0.5).abs() < 1e-3, "{hour}");
    }
}

mod grounds {
    use bevy::color::Srgba;
    use forage_viz::config::{AppConfig, Ground};
    use forage_viz::scene::{
        bloom_intensity, card_wall_pixel, grain, shade, soil_wall_pixel, ActivePalette,
    };

    #[test]
    fn only_glowing_palettes_have_light() {
        let config = AppConfig::embedded().unwrap();
        for palette in config.theme.palettes.clone() {
            let mut active = ActivePalette::from_config(&config.theme, &config.render);
            active.palette = palette;
            active.effects = true;
            let glows = active.palette.ground == Ground::Glow;
            assert_eq!(active.glows(), glows);
            assert_eq!(active.baked_glow() > 0.0, glows);
            assert_eq!(bloom_intensity(&config.render, &active) > 0.0, glows);
            assert_eq!(active.floor() == active.background(), glows);
        }
    }

    #[test]
    fn card_is_cut_above_a_shaded_bench() {
        let render = AppConfig::embedded().unwrap().render;
        let bench = Srgba::rgb(0.6, 0.6, 0.6);
        let pixel = |d, shadow| card_wall_pixel(d, shadow, bench, &render);
        assert_eq!(pixel(-2.0, -2.0)[3], 0, "card");
        assert_eq!(pixel(2.0, 9.0), [153, 153, 153, 255], "bench in the light");
        let shaded = pixel(2.0, -9.0);
        assert!(shaded[0] < 153 && shaded[3] == 255, "{shaded:?}");
    }

    #[test]
    fn raised_walls_cast_a_shadow_beside_them() {
        let render = AppConfig::embedded().unwrap().render;
        let wall = Srgba::rgb(0.4, 0.2, 0.1);
        let pixel = |d, shadow| soil_wall_pixel(d, shadow, wall, 0.0, &render);
        assert_eq!(pixel(3.0, 3.0), [102, 51, 26, 255]);
        assert_eq!(pixel(-9.0, -9.0)[3], 0);
        let shadow = pixel(-1.0, 9.0);
        assert_eq!(shadow[..3], [0, 0, 0]);
        assert!(shadow[3] > 0 && shadow[3] < 255);
        assert_eq!(shade(-render.shadow_blur, &render), 0.0);
        assert_eq!(shade(render.shadow_blur, &render), render.shadow_opacity);
    }

    #[test]
    fn grains_stay_in_range_and_do_not_move() {
        let render = AppConfig::embedded().unwrap().render;
        let grains: Vec<f32> = (0..400).map(|i| grain(i % 20, i / 20, &render)).collect();
        assert!(grains.iter().all(|g| g.abs() <= render.grain));
        let mean = grains.iter().sum::<f32>() / 400.0;
        assert!(mean.abs() < render.grain * 0.1, "{mean}");
        assert_eq!(grains[7], grain(7, 0, &render));
    }
}
