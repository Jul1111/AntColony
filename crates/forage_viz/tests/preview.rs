//! Map previews.

use forage_core::{Map, Vec2};
use forage_viz::maps;
use forage_viz::preview::{draw, PreviewColors};

const COLORS: PreviewColors = PreviewColors {
    background: [0, 0, 0],
    walls: [200, 200, 200],
    wall_opacity: 0.35,
    nest: [255, 0, 0],
    food: [0, 255, 0],
};

#[test]
fn preview_keeps_the_proportions_of_the_map() {
    let wide = draw(&Map::empty("m", 800.0, 200.0, 10.0), &COLORS, 100, 100);
    assert_eq!((wide.width, wide.height), (100, 25));
    let tall = draw(&Map::empty("m", 100.0, 400.0, 10.0), &COLORS, 100, 100);
    assert_eq!((tall.width, tall.height), (25, 100));
    assert_eq!(tall.pixels.len(), 2500);
}

#[test]
fn preview_shows_the_map_the_right_way_up() {
    let mut map = Map::empty("m", 100.0, 100.0, 5.0);
    map.nest.position = Vec2::new(20.0, 90.0);
    let preview = draw(&map, &COLORS, 100, 100);
    // y grows upward in the world, downward in the picture.
    assert_eq!(preview.pixels[10 * 100 + 20], COLORS.nest);
    assert_eq!(preview.pixels[90 * 100 + 20], COLORS.background);
}

#[test]
fn bundled_maps_show_nest_food_and_walls() {
    for name in maps::bundled_names() {
        let map = maps::load(name).unwrap();
        let preview = draw(&map, &COLORS, 120, 80);
        for color in [COLORS.nest, COLORS.food, COLORS.walls] {
            if color == COLORS.walls && map.walls.is_empty() {
                continue;
            }
            assert!(preview.pixels.contains(&color), "{name}: {color:?}");
        }
    }
}

#[test]
fn opaque_walls_are_filled_with_their_color() {
    let map = maps::load("double_bridge").unwrap();
    let opaque = PreviewColors {
        wall_opacity: 1.0,
        ..COLORS
    };
    let count = |colors: &PreviewColors| {
        let preview = draw(&map, colors, 120, 80);
        preview
            .pixels
            .iter()
            .filter(|p| **p == colors.walls)
            .count()
    };
    assert!(count(&opaque) > 4 * count(&COLORS));
}
