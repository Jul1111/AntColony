//! Editing a running simulation.

use forage_core::{
    AntParams, Edit, ForageError, ForageParams, Map, Pheromone, PheromoneParams, Simulation, Vec2,
};

const CELL: f32 = 4.0;
const DT: f32 = 1.0 / 60.0;

fn params() -> ForageParams {
    ForageParams {
        ants: AntParams {
            count: 200,
            spawn_per_second: 200.0,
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
    run(&mut sim, 3.0);
    assert!(sim.field(Pheromone::Home).total() > 0.0);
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
    let home = sim.field(Pheromone::Home).grid();
    for y in 0..home.height() {
        for x in 0..home.width() {
            if *sim.world().walls().get(x, y) {
                assert_eq!(*home.get(x, y), 0.0);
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
    run(&mut sim, 3.0);
    let at_nest = Vec2::new(50.0, 100.0);
    sim.apply(Edit::ErasePheromones {
        center: at_nest,
        radius: 30.0,
    })
    .unwrap();
    assert_eq!(sim.field(Pheromone::Home).sample(at_nest), 0.0);
    assert!(
        sim.field(Pheromone::Home).total() > 0.0,
        "traces outside the disc remain"
    );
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
    sim.mark_saved();
    assert!(!sim.has_unsaved_edits());
    let position = Vec2::new(100.0, 170.0);
    sim.apply(Edit::MoveNest { position }).unwrap();
    assert!(sim.has_unsaved_edits());
    sim.revert_map();
    assert!(!sim.has_unsaved_edits());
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
