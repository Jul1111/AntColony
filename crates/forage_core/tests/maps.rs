//! Map export: cells walls, empty maps, TOML round trip of an edited map.

use forage_core::{AntParams, Edit, ForageParams, Map, PheromoneParams, Shape, Simulation, Vec2};

const CELL: f32 = 4.0;

fn params() -> ForageParams {
    ForageParams {
        ants: AntParams {
            count: 10,
            spawn_per_second: 10.0,
            speed: 60.0,
            turn_rate_deg: 360.0,
            wander_deg: 90.0,
            sensor_angle_deg: 35.0,
            sensor_distance: 12.0,
            bounce_spread_deg: 45.0,
            give_up_time: 60.0,
        },
        pheromones: PheromoneParams {
            deposit: 1.0,
            decay_time: 20.0,
            evaporation: 0.05,
            diffusion: 0.0,
        },
    }
}

#[test]
fn cells_runs_alternate_free_and_wall_from_the_top() {
    // 2 rows of 4 cells of size 10: top row ..##, bottom row #...
    let shape = Shape::Cells {
        cell_size: 10.0,
        rows: vec![vec![2, 2], vec![0, 1]],
    };
    assert!(shape.contains(Vec2::new(25.0, 15.0)), "top row, cell 2");
    assert!(!shape.contains(Vec2::new(5.0, 15.0)), "top row, cell 0");
    assert!(shape.contains(Vec2::new(5.0, 5.0)), "bottom row, cell 0");
    assert!(!shape.contains(Vec2::new(15.0, 5.0)), "bottom row, cell 1");
    assert!(!shape.contains(Vec2::new(5.0, 25.0)), "above the rows");
    assert!(!shape.contains(Vec2::new(-1.0, 5.0)));
}

#[test]
fn cells_parse_from_toml() {
    let map: Map = toml::from_str(
        r#"
        name = "Cells"
        width = 40.0
        height = 20.0
        nest = { position = [35.0, 5.0], radius = 3.0 }
        [[walls]]
        kind = "cells"
        cell_size = 10.0
        rows = [[2, 2], [0, 1]]
        "#,
    )
    .unwrap();
    let world = map.build(CELL).unwrap();
    assert!(world.is_blocked(Vec2::new(25.0, 15.0)));
    assert!(!world.is_blocked(Vec2::new(25.0, 5.0)));
}

#[test]
fn empty_map_has_the_nest_in_the_middle() {
    let map = Map::empty("Blank", 300.0, 200.0, 15.0);
    let world = map.build(CELL).unwrap();
    assert_eq!(world.nest.position, Vec2::new(150.0, 100.0));
    assert!(world.food.is_empty());
    assert!(world.walls().cells().iter().all(|&w| !w));
}

#[test]
fn edited_map_round_trips_through_toml() {
    let original: Map = toml::from_str(include_str!("../../../maps/double_bridge.toml")).unwrap();
    let mut sim = Simulation::new(original, CELL, params(), Some(1)).unwrap();
    sim.apply(Edit::PaintWalls {
        center: Vec2::new(100.0, 450.0),
        radius: 15.0,
    })
    .unwrap();
    sim.apply(Edit::AddFood {
        position: Vec2::new(100.0, 50.0),
        radius: 10.0,
        amount: 77,
    })
    .unwrap();
    sim.apply(Edit::MoveNest {
        position: Vec2::new(60.0, 300.0),
    })
    .unwrap();
    for _ in 0..600 {
        sim.step(1.0 / 60.0);
    }

    let exported = sim.edited_map("Mine");
    let text = toml::to_string(&exported).unwrap();
    let parsed: Map = toml::from_str(&text).unwrap();
    assert_eq!(parsed, exported);
    assert_eq!(parsed.name, "Mine");

    let rebuilt = Simulation::new(parsed, CELL, params(), Some(1)).unwrap();
    sim.reset();
    assert_eq!(
        rebuilt.world(),
        sim.world(),
        "same walls, nest and full food"
    );
}

#[test]
fn map_without_walls_exports_no_wall_block() {
    let sim = Simulation::new(
        Map::empty("Blank", 100.0, 100.0, 10.0),
        CELL,
        params(),
        None,
    )
    .unwrap();
    assert!(sim.edited_map("Blank").walls.is_empty());
}
