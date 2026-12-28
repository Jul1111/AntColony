//! Editing a running simulation.

use forage_core::{Edit, ForageError, ForageParams, Map, Shape, Simulation, Vec2};

const CELL: f32 = 4.0;
const DT: f32 = 1.0 / 60.0;

/// The behaviour parameters of `config/default.toml`.
fn params() -> ForageParams {
    let mut p: ForageParams = toml::from_str(include_str!("../../../config/default.toml")).unwrap();
    p.ants.count = 200;
    p.ants.forager_share = 1.0;
    p.ants.scout_rate = 1e6;
    p.ants.drink_time = 0.0;
    p.ants.unload_time = 0.0;
    p.ants.full_loads = 0.0;
    p
}

fn sim() -> Simulation {
    let map: Map = toml::from_str(
        r#"
        name = "Field"
        width = 200.0
        height = 200.0
        nest = { position = [50.0, 100.0], radius = 10.0 }
        food = [{ position = [150.0, 100.0], radius = 10.0, amount = 100 }]
        "#,
    )
    .unwrap();
    Simulation::new(map, CELL, params(), Some(3)).unwrap()
}

fn run(sim: &mut Simulation, seconds: f32) {
    for _ in 0..(seconds / DT) as usize {
        sim.step(DT);
    }
}

#[test]
fn painted_walls_block_and_bump_the_revision() {
    let mut sim = sim();
    let p = Vec2::new(100.0, 40.0);
    sim.apply(Edit::PaintWalls {
        center: p,
        radius: 10.0,
    })
    .unwrap();
    assert!(sim.world().is_blocked(p));
    assert_eq!(sim.walls_revision(), 1);
    sim.apply(Edit::EraseWalls {
        center: p,
        radius: 10.0,
    })
    .unwrap();
    assert!(!sim.world().is_blocked(p));
    assert_eq!(sim.walls_revision(), 2);
    // Erasing nothing changes nothing.
    sim.apply(Edit::EraseWalls {
        center: p,
        radius: 10.0,
    })
    .unwrap();
    assert_eq!(sim.walls_revision(), 2);
}

#[test]
fn tiny_brush_still_paints_one_cell() {
    let mut sim = sim();
    let p = Vec2::new(101.0, 41.0);
    sim.apply(Edit::PaintWalls {
        center: p,
        radius: 0.1,
    })
    .unwrap();
    assert!(sim.world().is_blocked(p));
}

#[test]
fn nest_and_food_cannot_be_walled() {
    let mut sim = sim();
    sim.apply(Edit::PaintWalls {
        center: Vec2::new(50.0, 100.0),
        radius: 30.0,
    })
    .unwrap();
    sim.apply(Edit::PaintWalls {
        center: Vec2::new(150.0, 100.0),
        radius: 30.0,
    })
    .unwrap();
    assert!(!sim.world().is_blocked(Vec2::new(50.0, 100.0)));
    assert!(!sim.world().is_blocked(Vec2::new(150.0, 100.0)));
    assert!(
        sim.world().is_blocked(Vec2::new(50.0, 125.0)),
        "around the nest is painted"
    );
}

#[test]
fn walls_push_ants_out_and_clear_pheromones() {
    let mut sim = sim();
    run(&mut sim, 60.0);
    assert!(sim.trail().total() > 0.0);
    // Wall over the whole map except the protected nest and food.
    sim.apply(Edit::PaintWalls {
        center: Vec2::new(100.0, 100.0),
        radius: 200.0,
    })
    .unwrap();
    assert!(sim
        .ants()
        .iter()
        .all(|a| !sim.world().is_blocked(a.position)));
    // Only cells inside the nest / food discs may keep pheromone.
    let trail = sim.trail().grid();
    for y in 0..trail.height() {
        for x in 0..trail.width() {
            if *sim.world().walls().get(x, y) {
                assert_eq!(*trail.get(x, y), 0.0);
            }
        }
    }
}

#[test]
fn food_edits() {
    let mut sim = sim();
    sim.apply(Edit::AddFood {
        position: Vec2::new(100.0, 170.0),
        radius: 8.0,
        amount: 50,
        sugar: 1.0,
        places: None,
    })
    .unwrap();
    assert_eq!(sim.world().food.len(), 2);
    assert_eq!(sim.stats().remaining, 150);
    sim.apply(Edit::RemoveFood {
        position: Vec2::new(152.0, 101.0),
    })
    .unwrap();
    assert_eq!(sim.world().food.len(), 1);
    assert_eq!(sim.stats().remaining, 50);
    // Removing where there is nothing is fine.
    sim.apply(Edit::RemoveFood {
        position: Vec2::new(10.0, 10.0),
    })
    .unwrap();
}

#[test]
fn objects_cannot_be_placed_in_walls() {
    let mut sim = sim();
    let p = Vec2::new(100.0, 40.0);
    sim.apply(Edit::PaintWalls {
        center: p,
        radius: 10.0,
    })
    .unwrap();
    let food = Edit::AddFood {
        position: p,
        radius: 5.0,
        amount: 10,
        sugar: 1.0,
        places: None,
    };
    assert!(matches!(sim.apply(food), Err(ForageError::InvalidEdit(_))));
    assert!(matches!(
        sim.apply(Edit::MoveNest { position: p }),
        Err(ForageError::InvalidEdit(_))
    ));
    let outside = Edit::MoveNest {
        position: Vec2::new(-5.0, 10.0),
    };
    assert!(sim.apply(outside).is_err());
    let empty = Edit::AddFood {
        position: Vec2::new(20.0, 20.0),
        radius: 5.0,
        amount: 0,
        sugar: 1.0,
        places: None,
    };
    assert!(sim.apply(empty).is_err());
}

#[test]
fn nest_moves() {
    let mut sim = sim();
    let p = Vec2::new(100.0, 170.0);
    sim.apply(Edit::MoveNest { position: p }).unwrap();
    assert_eq!(sim.world().nest.position, p);
}

#[test]
fn pheromone_eraser_clears_only_the_disc() {
    let mut sim = sim();
    run(&mut sim, 60.0);
    let at_nest = Vec2::new(50.0, 100.0);
    sim.apply(Edit::ErasePheromones {
        center: at_nest,
        radius: 30.0,
    })
    .unwrap();
    assert_eq!(sim.trail().sample(at_nest), 0.0);
    assert!(sim.trail().total() > 0.0, "traces outside the disc remain");
}

#[test]
fn reset_keeps_edits_and_revert_drops_them() {
    let mut sim = sim();
    let wall = Vec2::new(100.0, 40.0);
    let nest = Vec2::new(100.0, 170.0);
    sim.apply(Edit::PaintWalls {
        center: wall,
        radius: 10.0,
    })
    .unwrap();
    sim.apply(Edit::MoveNest { position: nest }).unwrap();
    sim.apply(Edit::AddFood {
        position: Vec2::new(20.0, 20.0),
        radius: 8.0,
        amount: 30,
        sugar: 1.0,
        places: None,
    })
    .unwrap();
    run(&mut sim, 20.0);
    sim.reset();
    assert!(sim.world().is_blocked(wall));
    assert_eq!(sim.world().nest.position, nest);
    assert_eq!(sim.stats().remaining, 130, "food comes back full");
    let revision = sim.walls_revision();
    sim.revert_map();
    assert!(!sim.world().is_blocked(wall));
    assert_eq!(sim.world().nest.position, Vec2::new(50.0, 100.0));
    assert_eq!(sim.stats().remaining, 100);
    assert!(sim.walls_revision() > revision);
}

#[test]
fn map_edits_are_unsaved_until_saved_or_reverted() {
    let mut sim = sim();
    let center = Vec2::new(100.0, 40.0);
    let radius = 10.0;
    assert!(!sim.has_unsaved_edits());
    sim.apply(Edit::ErasePheromones { center, radius }).unwrap();
    sim.apply(Edit::EraseWalls { center, radius }).unwrap();
    assert!(!sim.has_unsaved_edits(), "nothing in the map changed");
    sim.apply(Edit::PaintWalls { center, radius }).unwrap();
    assert!(sim.has_unsaved_edits());
    sim.reset();
    assert!(sim.has_unsaved_edits(), "a reset keeps the edits");
    sim.mark_saved("Mine");
    assert_eq!(sim.map().name, "Mine");
    assert!(sim.map().build(CELL).unwrap().is_blocked(center));
    assert!(!sim.has_unsaved_edits());
    let position = Vec2::new(100.0, 170.0);
    sim.apply(Edit::MoveNest { position }).unwrap();
    assert!(sim.has_unsaved_edits());
    sim.revert_map();
    assert!(!sim.has_unsaved_edits());
    assert!(sim.world().is_blocked(center), "back to the saved map");
    assert_eq!(sim.world().nest.position, Vec2::new(50.0, 100.0));
}

fn paint(sim: &mut Simulation, x: f32) -> Vec2 {
    let center = Vec2::new(x, 40.0);
    sim.apply(Edit::PaintWalls {
        center,
        radius: 6.0,
    })
    .unwrap();
    center
}

#[test]
fn undo_and_redo_whole_steps() {
    let mut sim = sim();
    let blocked = |sim: &Simulation, points: [Vec2; 3]| points.map(|p| sim.world().is_blocked(p));
    sim.begin_undo_step();
    let a = paint(&mut sim, 80.0);
    let b = paint(&mut sim, 100.0);
    sim.begin_undo_step();
    let c = paint(&mut sim, 120.0);
    run(&mut sim, 1.0);
    let time = sim.time();

    assert!(sim.undo());
    assert_eq!(blocked(&sim, [a, b, c]), [true, true, false]);
    assert!(sim.undo());
    assert_eq!(blocked(&sim, [a, b, c]), [false; 3]);
    assert!(!sim.has_unsaved_edits(), "back to the original map");
    assert!(!sim.undo());
    assert!(sim.redo() && sim.redo());
    assert_eq!(blocked(&sim, [a, b, c]), [true; 3]);
    assert!(!sim.can_redo());
    assert_eq!(sim.time(), time, "the simulation goes on");

    assert!(sim.undo());
    sim.begin_undo_step();
    paint(&mut sim, 140.0);
    assert!(!sim.can_redo(), "a new edit drops the undone ones");
}

#[test]
fn undo_keeps_what_ants_ate() {
    let mut sim = sim();
    run(&mut sim, 60.0);
    let left = sim.stats().remaining;
    assert!(left < 100, "test setup: ants ate something");
    let position = Vec2::new(20.0, 20.0);
    sim.apply(Edit::AddFood {
        position,
        radius: 8.0,
        amount: 30,
        sugar: 1.0,
        places: None,
    })
    .unwrap();
    sim.undo();
    assert_eq!(sim.stats().remaining, left);
    sim.redo();
    assert_eq!(sim.stats().remaining, left + 30);
}

#[test]
fn undo_depth_is_limited() {
    let mut sim = sim();
    sim.set_undo_depth(2);
    for x in [80.0, 100.0, 120.0] {
        sim.begin_undo_step();
        paint(&mut sim, x);
    }
    assert!(sim.undo() && sim.undo());
    assert!(!sim.undo());
}

/// A colony whose ants all wait in the nest.
fn resting() -> Simulation {
    let mut params = params();
    params.ants.scout_rate = 0.0;
    let mut sim = Simulation::new(sim().map().clone(), CELL, params, Some(3)).unwrap();
    sim.step(DT);
    sim
}

/// Ants standing in a wall or out of the world: they could never leave.
fn stuck(sim: &Simulation) -> usize {
    let blocked = |position| sim.world().is_blocked(position);
    sim.ants().iter().filter(|a| blocked(a.position)).count()
}

#[test]
fn moving_the_nest_beside_a_wall_leaves_no_ant_in_it() {
    let mut sim = resting();
    paint(&mut sim, 100.0);
    sim.apply(Edit::MoveNest {
        position: Vec2::new(91.0, 40.0),
    })
    .unwrap();
    assert_eq!(stuck(&sim), 0);
}

#[test]
fn moving_the_nest_to_the_edge_of_the_map_keeps_the_ants_inside() {
    let mut sim = resting();
    sim.apply(Edit::MoveNest {
        position: Vec2::new(2.0, 100.0),
    })
    .unwrap();
    assert_eq!(stuck(&sim), 0);
    // Undoing takes them back, and redoing must be as safe.
    assert!(sim.undo());
    assert!(sim.redo());
    assert_eq!(stuck(&sim), 0);
}

#[test]
fn food_needs_a_sugar_content() {
    let mut sim = sim();
    for sugar in [0.0, -1.0, f32::NAN] {
        let food = Edit::AddFood {
            position: Vec2::new(100.0, 40.0),
            radius: 10.0,
            amount: 10,
            sugar,
            places: None,
        };
        assert!(sim.apply(food).is_err(), "{sugar} is accepted");
    }
}

#[test]
fn fast_ants_do_not_jump_over_thin_walls() {
    let mut params = params();
    params.ants.speed = 100.0;
    params.climate.temperature = 40.0;
    let mut map = sim().map().clone();
    // One cell thick, from the bottom to the top.
    map.walls = vec![Shape::Rect {
        min: Vec2::new(100.0, 0.0),
        max: Vec2::new(104.0, 200.0),
    }];
    let mut sim = Simulation::new(map, CELL, params, Some(3)).unwrap();
    for _ in 0..4000 {
        // The step of `ticks_per_second` in `config/default.toml`.
        sim.step(1.0 / 20.0);
        let crossed = sim.ants().iter().filter(|a| a.position.x > 104.0).count();
        assert_eq!(crossed, 0, "after {} s", sim.time());
    }
}
