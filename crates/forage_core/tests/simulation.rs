//! Integration tests for the foraging simulation.

use forage_core::{
    AntParams, AntState, ForageParams, Map, Pheromone, PheromoneField, PheromoneParams, Shape,
    Simulation, Vec2,
};

const SEED: u64 = 42;
const DT: f32 = 1.0 / 60.0;
const CELL: f32 = 4.0;

fn params() -> ForageParams {
    ForageParams {
        ants: AntParams {
            count: 300,
            spawn_per_second: 100.0,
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
            lifetime: 20.0,
            diffusion: 0.0,
        },
    }
}

fn map(text: &str) -> Map {
    toml::from_str(text).expect("map parses")
}

fn bundled_maps() -> Vec<Map> {
    [
        include_str!("../../../maps/double_bridge.toml"),
        include_str!("../../../maps/maze.toml"),
        include_str!("../../../maps/open_field.toml"),
    ]
    .into_iter()
    .map(map)
    .collect()
}

/// Nest and food 60 units apart in an empty field.
fn corridor() -> Map {
    map(r#"
        name = "Corridor"
        width = 200.0
        height = 80.0
        nest = { position = [40.0, 40.0], radius = 12.0 }
        food = [{ position = [100.0, 40.0], radius = 12.0, amount = 10000 }]
    "#)
}

fn run(sim: &mut Simulation, seconds: f32) {
    for _ in 0..(seconds / DT) as usize {
        sim.step(DT);
    }
}

#[test]
fn bundled_maps_build() {
    for map in bundled_maps() {
        let world = map
            .build(CELL)
            .unwrap_or_else(|e| panic!("{}: {e}", map.name));
        assert!(!world.is_blocked(world.nest.position), "{}", map.name);
        assert!(!world.food.is_empty(), "{}", map.name);
    }
}

#[test]
fn shapes_contain_their_points() {
    let rect = Shape::Rect {
        min: Vec2::new(0.0, 0.0),
        max: Vec2::new(10.0, 5.0),
    };
    assert!(rect.contains(Vec2::new(10.0, 5.0)));
    assert!(!rect.contains(Vec2::new(10.1, 5.0)));
    let segment = Shape::Segment {
        from: Vec2::new(0.0, 0.0),
        to: Vec2::new(10.0, 0.0),
        width: 2.0,
    };
    assert!(segment.contains(Vec2::new(5.0, 0.9)));
    assert!(segment.contains(Vec2::new(-0.9, 0.0)), "rounded cap");
    assert!(!segment.contains(Vec2::new(5.0, 1.1)));
}

#[test]
fn map_with_nest_in_a_wall_is_rejected() {
    let bad = map(r#"
        name = "Bad"
        width = 100.0
        height = 100.0
        nest = { position = [50.0, 50.0], radius = 5.0 }
        walls = [{ kind = "circle", center = [50.0, 50.0], radius = 20.0 }]
    "#);
    assert!(bad.build(CELL).is_err());
}

#[test]
fn evaporation_is_exponential() {
    let mut field = PheromoneField::new(Vec2::new(40.0, 40.0), CELL);
    let p = Vec2::new(10.0, 10.0);
    field.mark(p, 2.0);
    // Many small steps, as in a run: 37 % is left after one lifetime.
    let lifetime = 2820.0;
    for _ in 0..(lifetime / 0.05) as usize {
        field.evaporate(lifetime, 0.05);
    }
    let left = field.sample(p) / 2.0;
    assert!((left - (-1.0f32).exp()).abs() < 0.005, "{left}");
}

#[test]
fn diffusion_spreads_and_keeps_the_total() {
    let mut field = PheromoneField::new(Vec2::new(40.0, 40.0), CELL);
    let walls = forage_core::Grid::covering(Vec2::new(40.0, 40.0), CELL, false);
    let p = Vec2::new(20.0, 20.0);
    field.mark(p, 1.0);
    field.diffuse(1.0, 0.5, &walls);
    assert!(field.sample(p) < 1.0);
    assert!(field.sample(p + Vec2::new(CELL, 0.0)) > 0.0);
    assert!((field.total() - 1.0).abs() < 1e-5);
}

#[test]
fn ants_spawn_progressively_up_to_count() {
    let mut sim = Simulation::new(corridor(), CELL, params(), Some(SEED)).unwrap();
    run(&mut sim, 1.0);
    let after_one_second = sim.ants().len();
    assert!((95..=100).contains(&after_one_second), "{after_one_second}");
    run(&mut sim, 5.0);
    assert_eq!(sim.ants().len(), 300);
}

#[test]
fn ants_bring_food_home() {
    let mut sim = Simulation::new(corridor(), CELL, params(), Some(SEED)).unwrap();
    run(&mut sim, 30.0);
    let stats = sim.stats();
    assert!(stats.delivered > 0, "{stats:?}");
    assert_eq!(
        stats.delivered + stats.remaining + stats.carrying as u64,
        10000
    );
    assert!(sim.field(Pheromone::Food).total() > 0.0);
    assert!(sim.field(Pheromone::Home).total() > 0.0);
}

#[test]
fn ants_never_stand_in_walls() {
    for map in bundled_maps() {
        let mut sim = Simulation::new(map, CELL, params(), Some(SEED)).unwrap();
        for _ in 0..600 {
            sim.step(DT);
            assert!(sim
                .ants()
                .iter()
                .all(|a| !sim.world().is_blocked(a.position)));
        }
    }
}

#[test]
fn searching_ants_give_up_and_head_home() {
    let no_food = map(r#"
        name = "Empty"
        width = 400.0
        height = 400.0
        nest = { position = [200.0, 200.0], radius = 10.0 }
    "#);
    let mut p = params();
    p.ants.give_up_time = 2.0;
    let mut sim = Simulation::new(no_food, CELL, p, Some(SEED)).unwrap();
    run(&mut sim, 3.0);
    assert!(sim.ants().iter().any(|a| a.state == AntState::Homing));
}

#[test]
fn same_seed_gives_same_run() {
    let run_once = || {
        let mut sim = Simulation::new(corridor(), CELL, params(), Some(SEED)).unwrap();
        run(&mut sim, 10.0);
        (sim.stats(), sim.ants().to_vec())
    };
    assert_eq!(run_once(), run_once());
}

#[test]
fn reset_replays_the_same_run() {
    let mut sim = Simulation::new(corridor(), CELL, params(), Some(SEED)).unwrap();
    run(&mut sim, 5.0);
    let first = (sim.stats(), sim.ants().to_vec());
    run(&mut sim, 5.0);
    sim.reset();
    assert_eq!(sim.ants().len(), 0);
    assert_eq!(sim.time(), 0.0);
    run(&mut sim, 5.0);
    assert_eq!((sim.stats(), sim.ants().to_vec()), first);
}

#[test]
fn lowering_the_ant_count_removes_ants() {
    let mut sim = Simulation::new(corridor(), CELL, params(), Some(SEED)).unwrap();
    run(&mut sim, 5.0);
    let mut p = params();
    p.ants.count = 10;
    sim.set_params(p).unwrap();
    assert_eq!(sim.ants().len(), 10);
}

#[test]
fn invalid_params_are_rejected() {
    let mut p = params();
    p.ants.speed = 0.0;
    assert!(Simulation::new(corridor(), CELL, p, None).is_err());
    let mut p = params();
    p.ants.sensor_angle_deg = 200.0;
    assert!(Simulation::new(corridor(), CELL, p, None).is_err());
    let mut p = params();
    p.pheromones.decay_time = 0.0;
    assert!(Simulation::new(corridor(), CELL, p, None).is_err());
    assert!(Simulation::new(corridor(), 0.0, params(), None).is_err());
}

#[test]
fn deposit_decays_with_time_since_the_last_source() {
    let p = params().pheromones;
    assert_eq!(p.deposit_after(0.0), 1.0);
    assert!((p.deposit_after(20.0) - (-1.0f32).exp()).abs() < 1e-6);
}

#[test]
fn marks_keep_the_strongest_trace() {
    let mut field = PheromoneField::new(Vec2::new(40.0, 40.0), CELL);
    let p = Vec2::new(10.0, 10.0);
    field.mark(p, 0.5);
    field.mark(p, 0.3);
    assert_eq!(field.sample(p), 0.5);
    field.mark(p, 0.8);
    assert_eq!(field.sample(p), 0.8);
}

/// Food pheromone summed over the cells of a horizontal band of the double bridge.
fn food_in_band(sim: &Simulation, y_min: f32, y_max: f32) -> f32 {
    let field = sim.field(Pheromone::Food);
    let mut total = 0.0;
    let mut x = 200.0 + CELL / 2.0;
    while x < 600.0 {
        let mut y = y_min + CELL / 2.0;
        while y < y_max {
            total += field.sample(Vec2::new(x, y));
            y += CELL;
        }
        x += CELL;
    }
    total
}

#[test]
fn double_bridge_prefers_the_short_route() {
    let map = bundled_maps().remove(0);
    assert_eq!(map.name, "Double bridge");
    let mut p = params();
    p.ants.count = 2000;
    let mut sim = Simulation::new(map, CELL, p, Some(1)).unwrap();
    run(&mut sim, 30.0);
    // Short route: corridor between y = 290 and 350; long route: below y = 100.
    let short = food_in_band(&sim, 290.0, 350.0);
    let long = food_in_band(&sim, 0.0, 100.0);
    assert!(short > 2.0 * long, "short {short}, long {long}");
    assert!(sim.stats().delivered > 0);
}

#[test]
fn reset_with_seed_changes_the_run() {
    let mut sim = Simulation::new(corridor(), CELL, params(), Some(SEED)).unwrap();
    run(&mut sim, 2.0);
    let first = sim.ants().to_vec();
    sim.reset_with_seed(Some(SEED + 1));
    assert_eq!(sim.seed(), SEED + 1);
    assert_eq!(sim.time(), 0.0);
    run(&mut sim, 2.0);
    assert_ne!(sim.ants().to_vec(), first);
}

/// The values of `config/default.toml`, where one unit is one millimetre.
fn realistic() -> ForageParams {
    let mut p = params();
    p.ants.count = 1000;
    p.ants.spawn_per_second = 42.0;
    p.ants.speed = 25.0;
    p.ants.turn_rate_deg = 150.0;
    p.ants.wander_deg = 37.5;
    p.ants.sensor_distance = 10.0;
    p.ants.give_up_time = 144.0;
    p.pheromones.decay_time = 48.0;
    p.pheromones.lifetime = 2820.0;
    p
}

#[test]
fn ants_walk_at_their_speed_in_millimetres_per_second() {
    let mut p = realistic();
    p.ants.count = 1;
    p.ants.wander_deg = 0.0;
    let field = map(r#"
        name = "Field"
        width = 1000.0
        height = 1000.0
        nest = { position = [500.0, 500.0], radius = 5.0 }
    "#);
    let mut sim = Simulation::new(field, CELL, p, Some(SEED)).unwrap();
    while sim.ants().is_empty() {
        sim.step(0.05);
    }
    let start = sim.ants()[0].position;
    for _ in 0..200 {
        sim.step(0.05);
    }
    let walked = sim.ants()[0].position.distance(start);
    assert!((walked - 250.0).abs() < 1.0, "{walked} mm in 10 s");
}

#[test]
fn pose_moves_from_the_previous_step_to_the_current_one() {
    let mut sim = Simulation::new(corridor(), CELL, realistic(), Some(SEED)).unwrap();
    for _ in 0..100 {
        sim.step(0.05);
    }
    let before: Vec<Vec2> = sim.ants().iter().map(|a| a.position).collect();
    sim.step(0.05);
    for (ant, before) in sim.ants().iter().zip(before) {
        assert_eq!(ant.pose_at(0.0).0, before);
        assert!(ant.pose_at(1.0).0.distance(ant.position) < 1e-3);
        let middle = ant.pose_at(0.5).0;
        assert!(middle.distance((before + ant.position) / 2.0) < 1e-3);
    }
}

/// Seconds until half of the food of the double bridge is delivered.
fn half_time(steps_per_second: f32, seed: u64) -> f32 {
    let map = bundled_maps().remove(0);
    let half = map.food.iter().map(|f| f.amount).sum::<u32>() / 2;
    let mut sim = Simulation::new(map, CELL, realistic(), Some(seed)).unwrap();
    let dt = 1.0 / steps_per_second;
    while sim.stats().delivered < u64::from(half) {
        sim.step(dt);
        assert!(sim.time() < 3600.0, "less than half delivered in an hour");
    }
    sim.time() as f32
}

#[test]
fn fewer_steps_per_second_give_the_same_foraging() {
    let mean = |rate| (1..=3).map(|seed| half_time(rate, seed)).sum::<f32>() / 3.0;
    let (coarse, fine) = (mean(20.0), mean(60.0));
    assert!(
        (coarse / fine - 1.0).abs() < 0.2,
        "{coarse} s at 20 steps/s, {fine} s at 60"
    );
}
