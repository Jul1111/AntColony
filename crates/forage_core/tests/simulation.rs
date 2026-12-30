//! Integration tests for the foraging simulation.

use forage_core::{
    eagerness, recall_chance, trail_response, unload_time, AntState, ForageParams, Grid, Map,
    PheromoneField, Shape, Simulation, Vec2,
};

const SEED: u64 = 42;
const DT: f32 = 1.0 / 60.0;
const CELL: f32 = 4.0;

/// The behaviour parameters of `config/default.toml`.
fn params() -> ForageParams {
    let mut p: ForageParams = toml::from_str(include_str!("../../../config/default.toml")).unwrap();
    p.ants.count = 300;
    everyone_out(&mut p);
    p
}

/// Every worker forages at once and never stops, to test how ants find their way.
fn everyone_out(p: &mut ForageParams) {
    p.ants.forager_share = 1.0;
    p.ants.scout_rate = 1e6;
    p.ants.drink_time = 0.0;
    p.ants.unload_time = 0.0;
    p.ants.full_loads = 0.0;
}

fn map(text: &str) -> Map {
    toml::from_str(text).expect("map parses")
}

/// The bundled map called `name`.
fn bundled(name: &str) -> Map {
    let mut maps = bundled_maps().into_iter();
    maps.find(|map| map.name == name).unwrap()
}

fn bundled_maps() -> Vec<Map> {
    [
        include_str!("../../../maps/detour.toml"),
        include_str!("../../../maps/double_bridge.toml"),
        include_str!("../../../maps/garden.toml"),
        include_str!("../../../maps/maze.toml"),
        include_str!("../../../maps/open_field.toml"),
        include_str!("../../../maps/rooms.toml"),
        include_str!("../../../maps/two_sources.toml"),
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
fn ants_bring_food_home_on_every_bundled_map() {
    std::thread::scope(|scope| {
        for map in bundled_maps() {
            scope.spawn(move || {
                let name = map.name.clone();
                let mut sim = Simulation::new(map, CELL, params(), Some(SEED)).unwrap();
                run(&mut sim, 3600.0);
                assert!(sim.stats().delivered > 0, "{name}");
            });
        }
    });
}

#[test]
fn most_loaded_ants_take_the_shorter_way_round_a_wall() {
    // Left and right of the wall of the map "Detour", over several seeds.
    let sides = std::thread::scope(|scope| {
        let runs: Vec<_> = (0..4)
            .map(|seed| {
                scope.spawn(move || {
                    let detour = bundled("Detour");
                    let (middle, wall) = (detour.width / 2.0, 250.0);
                    let mut sim = Simulation::new(detour, CELL, params(), Some(seed)).unwrap();
                    let mut sides = [0u32; 2];
                    for _ in 0..(3600.0 / DT) as usize {
                        sim.step(DT);
                        for ant in sim.ants().iter().filter(|a| a.state == AntState::Carrying) {
                            if ant.pose_at(0.0).0.y >= wall && ant.position.y < wall {
                                sides[usize::from(ant.position.x > middle)] += 1;
                            }
                        }
                    }
                    sides
                })
            })
            .collect();
        runs.into_iter().fold([0, 0], |total, run| {
            let run = run.join().unwrap();
            [total[0] + run[0], total[1] + run[1]]
        })
    });
    assert!(sides[1] > 2 * sides[0], "{sides:?}");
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
    field.add(p, 2.0);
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
    field.add(p, 1.0);
    field.diffuse(1.0, 0.5, &walls);
    assert!(field.sample(p) < 1.0);
    assert!(field.sample(p + Vec2::new(CELL, 0.0)) > 0.0);
    assert!((field.total() - 1.0).abs() < 1e-5);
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
    assert!(sim.trail().total() > 0.0);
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
    p.ants.ignore_trail = 1.5;
    assert!(Simulation::new(corridor(), CELL, p, None).is_err());
    let mut p = params();
    p.pheromones.threshold = 0.0;
    assert!(Simulation::new(corridor(), CELL, p, None).is_err());
    assert!(Simulation::new(corridor(), 0.0, params(), None).is_err());
}

/// Trail summed over the cells of a horizontal band of the double bridge.
fn trail_in_band(sim: &Simulation, y_min: f32, y_max: f32) -> f32 {
    let field = sim.trail();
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
    let map = bundled("Double bridge");
    assert_eq!(map.name, "Double bridge");
    let mut p = params();
    p.ants.count = 2000;
    let mut sim = Simulation::new(map, CELL, p, Some(1)).unwrap();
    run(&mut sim, 200.0);
    // Short route: corridor between y = 290 and 350; long route: below y = 100.
    let short = trail_in_band(&sim, 290.0, 350.0);
    let long = trail_in_band(&sim, 0.0, 100.0);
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

#[test]
fn ants_walk_at_their_speed_in_millimetres_per_second() {
    let mut p = params();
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
    let mut sim = Simulation::new(corridor(), CELL, params(), Some(SEED)).unwrap();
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
    let map = bundled("Double bridge");
    let half = map.food.iter().map(|f| f.amount).sum::<u32>() / 2;
    let mut sim = Simulation::new(map, CELL, params(), Some(seed)).unwrap();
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

#[test]
fn laid_amounts_add_up() {
    let mut field = PheromoneField::new(Vec2::new(40.0, 40.0), CELL);
    let p = Vec2::new(10.0, 10.0);
    field.add(p, 0.5);
    field.add(p, 0.25);
    assert_eq!(field.sample(p), 0.75);
    field.add(Vec2::new(-1.0, 10.0), 1.0);
    assert_eq!(field.total(), 0.75, "outside is ignored");
}

#[test]
fn ants_favour_the_stronger_side() {
    let trail = params().pheromones;
    let response = |left, right| trail_response(left, right, &trail);
    assert_eq!(response(5.0, 5.0), 0.0);
    assert_eq!(response(10.0, 30.0), -response(30.0, 10.0));
    // The chances of taking each side follow the square of the levels: 9 to 1.
    assert!((response(3000.0, 1000.0) - 0.8).abs() < 0.01);
    assert!(response(0.02, 0.0) < 0.05, "not perceived");
}

/// A colony that finds nothing on `walls` and gives up after `give_up_time`.
fn without_food(walls: &str, give_up_time: f32, path_error: f32) -> Simulation {
    let empty = map(&format!(
        r#"
        name = "Empty"
        width = 600.0
        height = 400.0
        nest = {{ position = [100.0, 200.0], radius = 15.0 }}
        walls = [{walls}]
    "#
    ));
    let mut p = params();
    p.ants.count = 100;
    p.ants.give_up_time = give_up_time;
    p.ants.path_error = path_error;
    Simulation::new(empty, CELL, p, Some(SEED)).unwrap()
}

/// Seconds the ants needed to come home, for every return during `seconds`.
fn returns(sim: &mut Simulation, seconds: f32) -> Vec<f32> {
    let mut returns = Vec::new();
    let mut before: Vec<(AntState, f32)> = Vec::new();
    for _ in 0..(seconds / DT) as usize {
        sim.step(DT);
        for (ant, &(state, elapsed)) in sim.ants().iter().zip(&before) {
            if state == AntState::Homing && ant.state == AntState::Resting {
                returns.push(elapsed);
            }
        }
        before = sim.ants().iter().map(|a| (a.state, a.elapsed)).collect();
    }
    returns
}

#[test]
fn ants_walk_home_without_any_trail() {
    let mut sim = without_food("", 20.0, 0.0);
    let returns = returns(&mut sim, 120.0);
    assert_eq!(sim.trail().total(), 0.0);
    assert!(returns.len() > 150, "{} returns", returns.len());
    // At most 20 s away at the same speed: straight home, plus the turn.
    let longest = returns.iter().copied().fold(0.0, f32::max);
    assert!(longest < 25.0, "{longest} s");
}

#[test]
fn ants_get_around_a_wall_on_their_way_home() {
    // An ant behind the wall cannot walk straight to the nest.
    let wall = r#"{ kind = "rect", min = [180.0, 80.0], max = [200.0, 320.0] }"#;
    let mut sim = without_food(wall, 40.0, 10.0);
    let mut behind = 0;
    for _ in 0..(600.0 / DT) as usize {
        sim.step(DT);
        behind += sim
            .ants()
            .iter()
            .filter(|a| a.is_inbound() && a.position.x > 200.0)
            .count();
        assert!(
            sim.ants()
                .iter()
                .all(|a| !a.is_inbound() || a.elapsed < 240.0),
            "an ant is lost"
        );
    }
    assert!(behind > 0, "the wall was never in the way");
}

#[test]
fn ants_go_on_when_the_wall_they_follow_is_erased() {
    let wall = r#"{ kind = "rect", min = [180.0, 20.0], max = [200.0, 380.0] }"#;
    let mut sim = without_food(wall, 40.0, 10.0);
    for _ in 0..(90.0 / DT) as usize {
        sim.step(DT);
    }
    sim.apply(forage_core::Edit::EraseWalls {
        center: Vec2::new(190.0, 200.0),
        radius: 250.0,
    })
    .unwrap();
    for _ in 0..(60.0 / DT) as usize {
        sim.step(DT);
    }
    let late = |a: &&forage_core::Ant| a.is_inbound() && a.elapsed > 60.0;
    let late = sim.ants().iter().filter(late).count();
    assert_eq!(late, 0, "ants still turn around");
}

#[test]
fn ants_search_around_when_the_nest_is_not_where_they_believe() {
    let mut sim = without_food("", 20.0, 0.0);
    for _ in 0..(25.0 / DT) as usize {
        sim.step(DT);
    }
    // They all remember the old place, 80 mm away.
    sim.apply(forage_core::Edit::MoveNest {
        position: Vec2::new(100.0, 280.0),
    })
    .unwrap();
    let returns = returns(&mut sim, 300.0);
    assert!(returns.len() > 80, "{} returns", returns.len());
}

#[test]
fn path_error_grows_with_the_distance() {
    let mut p = params();
    p.ants.count = 400;
    p.ants.give_up_time = 1000.0;
    let field = map(r#"
        name = "Field"
        width = 4000.0
        height = 4000.0
        nest = { position = [2000.0, 2000.0], radius = 5.0 }
    "#);
    let mut sim = Simulation::new(field, CELL, p.clone(), Some(SEED)).unwrap();
    let mut spread_after = |metres: f32| {
        while sim.time() as f32 * p.ants.speed < metres * 1000.0 {
            sim.step(DT);
        }
        let nest = sim.world().nest.position;
        let squares: f32 = sim
            .ants()
            .iter()
            .map(|a| (a.position + a.home).distance_squared(nest))
            .sum();
        (squares / sim.ants().len() as f32).sqrt()
    };
    let (one, four) = (spread_after(1.0), spread_after(4.0));
    assert!((one - 10.0).abs() < 1.5, "{one} mm after 1 m");
    assert!((four - 20.0).abs() < 3.0, "{four} mm after 4 m");
}

#[test]
fn some_trips_ignore_the_trail() {
    let mut p = params();
    p.ants.count = 5000;
    let mut sim = Simulation::new(corridor(), CELL, p, Some(SEED)).unwrap();
    sim.step(DT);
    let ignoring = sim.ants().iter().filter(|a| a.ignores_trail).count() as f32;
    let share = ignoring / sim.ants().len() as f32;
    assert!((share - 0.13).abs() < 0.02, "{share}");
}

/// Simulates `map` until `share` of its food is delivered; the time it took and
/// how many ants have been walking home for more than ten minutes: with food, and
/// empty-handed.
fn deliver(map: Map, share: f32, seed: u64) -> (f64, usize, usize) {
    let mut p = params();
    p.ants.count = 2000;
    let name = map.name.clone();
    let mut sim = Simulation::new(map, CELL, p, Some(seed)).unwrap();
    let wanted = (sim.stats().remaining as f32 * share) as u64;
    while sim.stats().delivered < wanted {
        sim.step(0.05);
        assert!(sim.time() < 1800.0, "{name}: {:?}", sim.stats());
    }
    let late = |state| {
        let ants = sim.ants().iter();
        ants.filter(|a| a.state == state && a.elapsed > 600.0)
            .count()
    };
    (sim.time(), late(AntState::Carrying), late(AntState::Homing))
}

#[test]
fn double_bridge_is_emptied() {
    let (time, laden, empty) = deliver(bundled("Double bridge"), 0.98, 1);
    assert!(
        time < 600.0 && laden + empty == 0,
        "{time} s, {laden} and {empty} late"
    );
}

#[test]
fn ants_get_home_through_the_maze() {
    // Those that gave up have no route to retrace: they may search for long.
    let (_, laden, _) = deliver(bundled("Maze"), 0.5, 1);
    // From 7 to 36 of 2,000 ants with eight seeds.
    assert!(laden < 60, "{laden} late");
}

/// With seed 2, trails to two sources merge beside the nest: ants must not
/// follow them past it, from one source to the other.
#[test]
fn trails_are_not_followed_past_the_nest() {
    let (time, laden, empty) = deliver(bundled("Open field"), 0.98, 2);
    assert!(
        time < 300.0 && laden + empty == 0,
        "{time} s, {laden} and {empty} late"
    );
}

#[test]
fn rich_and_far_food_is_marked_more() {
    let trail = params().pheromones;
    let near = |value: f32, wanted: f32| assert!((value - wanted).abs() < 1e-3, "{value}");
    near(trail.sugar_factor(1.0) / trail.sugar_factor(0.1), 1.43);
    near(trail.sugar_factor(2.0), 1.0);
    near(trail.sugar_factor(0.05), trail.sugar_factor(0.1));
    assert!(trail.sugar_factor(0.3) > trail.sugar_factor(0.1));
    near(
        trail.distance_factor(1000.0) / trail.distance_factor(200.0),
        4.0,
    );
    near(trail.distance_factor(5000.0), 1.0);
}

/// Total trail in the thirds of the corridor beside the nest and beside the food,
/// after `seconds` and with `edit` applied to the parameters.
fn marks(seconds: f32, edit: impl Fn(&mut ForageParams)) -> (f32, f32) {
    let long = map(r#"
        name = "Long"
        width = 500.0
        height = 60.0
        nest = { position = [30.0, 30.0], radius = 15.0 }
        food = [{ position = [470.0, 30.0], radius = 15.0, amount = 100000 }]
    "#);
    let mut p = params();
    p.pheromones.lifetime = 1e9;
    edit(&mut p);
    let mut sim = Simulation::new(long, CELL, p, Some(SEED)).unwrap();
    for _ in 0..(seconds * 20.0) as usize {
        sim.step(0.05);
    }
    let grid = sim.trail().grid();
    let sum = |from: usize, to: usize| -> f32 {
        (from..to)
            .flat_map(|x| (0..grid.height()).map(move |y| (x, y)))
            .map(|(x, y)| *grid.get(x, y))
            .sum()
    };
    let third = grid.width() / 3;
    (sum(0, third), sum(2 * third, grid.width()))
}

#[test]
fn ants_coming_home_mark_most_beside_the_food() {
    let (nest, food) = marks(80.0, |p| p.pheromones.outbound = 0.0);
    assert!(food > 4.0 * nest && nest > 0.0, "{nest} {food}");
}

#[test]
fn ants_going_back_to_food_mark_beside_the_nest() {
    let (without, _) = marks(80.0, |p| p.pheromones.outbound = 0.0);
    let (with, _) = marks(80.0, |p| p.pheromones.outbound = 1.0);
    assert!(with > 1.5 * without, "{without} {with}");
}

#[test]
fn silent_ants_lay_nothing() {
    assert_eq!(marks(80.0, |p| p.pheromones.silent_share = 1.0), (0.0, 0.0));
}

#[test]
fn ants_add_less_to_strong_trails() {
    let (_, new) = marks(80.0, |p| p.pheromones.crowding = 1e9);
    let (_, crowded) = marks(80.0, |p| p.pheromones.crowding = 1.0);
    assert!(crowded < 0.8 * new, "{crowded} {new}");
}

#[test]
fn u_turns_depend_on_the_way_and_on_the_trail() {
    let p = params();
    let rate = |degrees: f32, level| forage_core::u_turn_rate(degrees.to_radians(), level, &p);
    assert_eq!(rate(0.0, 1.0), 0.0);
    assert!(rate(45.0, 1.0) < rate(90.0, 1.0) && rate(90.0, 1.0) < rate(180.0, 1.0));
    let crowded = 2.0 * p.pheromones.crowding;
    assert!(rate(180.0, crowded) < 0.5 * rate(180.0, 1.0));
    assert!(rate(180.0, 0.0) <= p.ants.u_turn_rate);
}

#[test]
fn exploring_ants_mark_nothing_on_their_way_out() {
    let explore = |outbound: f32| {
        marks(80.0, move |p| {
            p.ants.ignore_trail = 1.0;
            p.pheromones.outbound = outbound;
        })
    };
    assert_eq!(explore(1.0), explore(0.0));
}

/// The corridor with the default behaviour of the colony.
fn colony(edit: impl Fn(&mut ForageParams)) -> Simulation {
    let mut p: ForageParams = toml::from_str(include_str!("../../../config/default.toml")).unwrap();
    p.ants.count = 500;
    edit(&mut p);
    Simulation::new(corridor(), CELL, p, Some(SEED)).unwrap()
}

#[test]
fn only_foragers_leave_the_nest() {
    let mut sim = colony(|p| p.ants.scout_rate = 1e6);
    sim.step(0.05);
    let stats = sim.stats();
    assert_eq!((stats.outside(), stats.resting), (100, 400));
}

#[test]
fn scouts_leave_one_by_one() {
    let mut sim = colony(|p| p.ants.recruits = 0.0);
    let position = sim.world().food[0].position;
    sim.apply(forage_core::Edit::RemoveFood { position })
        .unwrap();
    let mut left = 0;
    let mut before = 0;
    for _ in 0..(600 * 20) {
        sim.step(0.05);
        let out = sim.stats().outside();
        left += out.saturating_sub(before);
        before = out;
    }
    // 100 foragers, one trip per hour, for ten minutes: about 17.
    assert!((6..=40).contains(&left), "{left}");
}

#[test]
fn foragers_back_with_food_recruit_others() {
    let delivered = |recruits: f32, sugar: f32| {
        let mut sim = colony(|p| {
            p.ants.recruits = recruits;
            p.ants.scout_rate = 1.0;
            // Room for all: a crowd would hide what recruitment brings.
            p.ants.drinking_space = 0.0;
        });
        sim.apply(forage_core::Edit::RemoveFood {
            position: sim.world().food[0].position,
        })
        .unwrap();
        let food = corridor().food.remove(0);
        sim.apply(forage_core::Edit::AddFood {
            position: food.position,
            radius: food.radius,
            amount: 100_000,
            sugar,
            places: None,
        })
        .unwrap();
        run(&mut sim, 1200.0);
        sim.stats().delivered
    };
    let (alone, poor, rich) = (
        delivered(0.0, 1.0),
        delivered(0.4, 0.1),
        delivered(0.4, 1.0),
    );
    assert!(2 * rich > 3 * alone, "{alone} {rich}");
    assert!(poor <= rich, "{poor} {rich}");
}

#[test]
fn ants_stop_to_drink_and_to_unload() {
    let trip = |drink: f32, unload: f32| {
        let mut sim = colony(|p| {
            p.ants.count = 5;
            p.ants.scout_rate = 1e6;
            p.ants.recruits = 0.0;
            p.ants.ignore_trail = 0.0;
            p.ants.drink_time = drink;
            p.ants.unload_time = unload;
        });
        let (mut drinking, mut resting) = (0, 0);
        while sim.stats().delivered < 1 {
            sim.step(0.05);
            drinking += usize::from(sim.ants()[0].is_drinking());
            assert!(sim.time() < 3600.0);
        }
        while sim.ants()[0].state == AntState::Resting {
            sim.step(0.05);
            resting += 1;
        }
        (drinking as f32 * 0.05, resting as f32 * 0.05)
    };
    let (drinking, resting) = trip(30.0, 12.0);
    assert!((drinking - 30.0).abs() < 0.2, "{drinking}");
    assert!((resting - 12.0).abs() < 0.2, "{resting}");
    assert!(trip(0.0, 0.0).0 == 0.0);
}

#[test]
fn resting_ants_move_with_the_nest() {
    let mut sim = colony(|p| p.ants.scout_rate = 0.0);
    sim.step(0.05);
    let position = sim.world().nest.position + Vec2::new(15.0, 0.0);
    sim.apply(forage_core::Edit::MoveNest { position }).unwrap();
    assert!(sim
        .ants()
        .iter()
        .all(|a| sim.world().nest.contains(a.position)));
    assert!(sim.undo());
    assert!(sim
        .ants()
        .iter()
        .all(|a| sim.world().nest.contains(a.position)));
}

/// Nest and food in line, on both sides of a wall open at the top only.
fn behind_a_wall() -> Map {
    map(r#"
        name = "Wall"
        width = 300.0
        height = 200.0
        nest = { position = [50.0, 50.0], radius = 15.0 }
        food = [{ position = [250.0, 50.0], radius = 15.0, amount = 100000 }]
        walls = [{ kind = "rect", min = [145.0, 0.0], max = [157.0, 150.0] }]
    "#)
}

/// Ants that lay no trail and only have their memory, which fails or never does.
fn without_trail(map: Map, recall: f32) -> Simulation {
    let mut p = params();
    p.ants.count = 100;
    p.ants.recall_first = recall;
    p.ants.recall_third = recall;
    p.pheromones.deposit = 0.0;
    Simulation::new(map, CELL, p, Some(SEED)).unwrap()
}

#[test]
fn ants_remember_better_after_several_visits() {
    let ants = params().ants;
    assert_eq!(recall_chance(0, &ants), 0.0);
    assert_eq!(recall_chance(1, &ants), 0.746);
    let second = recall_chance(2, &ants);
    assert!(second > 0.746 && second < 0.953, "{second}");
    assert_eq!(recall_chance(3, &ants), 0.953);
    assert_eq!(recall_chance(50, &ants), 0.953);
}

#[test]
fn recall_chances_are_checked() {
    for wrong in [-0.1, 1.1, f32::NAN] {
        let mut p = params();
        p.ants.recall_first = wrong;
        assert!(p.validate().is_err(), "{wrong}");
    }
    let mut p = params();
    p.ants.route_step = 0.0;
    assert!(p.validate().is_err());
}

#[test]
fn ants_go_back_to_food_from_memory() {
    let delivered = |recall: f32| {
        let mut sim = without_trail(behind_a_wall(), recall);
        run(&mut sim, 1200.0);
        sim.stats().delivered
    };
    let (without, with) = (delivered(0.0), delivered(1.0));
    assert!(with > 2 * without, "{without} {with}");
}

#[test]
fn remembered_routes_go_around_walls() {
    let mut sim = without_trail(behind_a_wall(), 1.0);
    run(&mut sim, 900.0);
    let mut known = 0;
    for ant in sim.ants().iter().filter(|a| !a.route().is_empty()) {
        known += 1;
        let route = ant.route();
        assert!(route[0].distance(sim.world().nest.position) < 40.0);
        assert!(route[route.len() - 1].distance(Vec2::new(250.0, 50.0)) < 20.0);
        assert!(route.iter().all(|&p| !sim.world().is_blocked(p)));
        assert!(route.iter().any(|p| p.y > 140.0), "through the wall");
    }
    assert!(known > 10, "{known}");
}

#[test]
fn ants_only_retrace_their_route_home_when_a_wall_is_in_the_way() {
    // Share of the time spent retracing the route among ants bringing food.
    let retracing = |map: Map| {
        let mut sim = without_trail(map, 1.0);
        let (mut carrying, mut following) = (0, 0);
        for _ in 0..(900.0 / DT) as usize {
            sim.step(DT);
            for ant in sim.ants().iter().filter(|a| a.state == AntState::Carrying) {
                carrying += 1;
                following += usize::from(ant.is_following_route());
            }
        }
        following as f32 / carrying as f32
    };
    let (open, walled) = (retracing(corridor()), retracing(behind_a_wall()));
    // In the open, only lost ants that reach the edge of the map.
    assert!(open < 0.001, "{open}");
    assert!(walled > 0.5, "{walled}");
}

#[test]
fn ants_forget_a_source_that_is_gone() {
    let mut sim = without_trail(corridor(), 1.0);
    run(&mut sim, 300.0);
    assert!(sim.ants().iter().any(|a| !a.route().is_empty()));
    let position = sim.world().food[0].position;
    sim.apply(forage_core::Edit::RemoveFood { position })
        .unwrap();
    run(&mut sim, 1500.0);
    assert!(sim.ants().iter().all(|a| a.route().is_empty()));
}

#[test]
fn a_new_wall_across_the_route_does_not_stop_the_colony() {
    let mut sim = without_trail(corridor(), 1.0);
    run(&mut sim, 300.0);
    let before = sim.stats().delivered;
    sim.apply(forage_core::Edit::PaintWalls {
        center: Vec2::new(70.0, 40.0),
        radius: 14.0,
    })
    .unwrap();
    run(&mut sim, 900.0);
    let after = sim.stats().delivered;
    assert!(after > before + 50, "{before} {after}");
}

/// Whether an ant that is out of the nest and not drinking stands still. It only
/// starts walking one step after it leaves (`elapsed` is still 0).
fn is_halted(ant: &forage_core::Ant) -> bool {
    ant.state != AntState::Resting
        && ant.elapsed > 0.0
        && !ant.is_drinking()
        && ant.pose_at(0.0) == ant.pose_at(1.0)
}

#[test]
fn ants_that_meet_stop_for_a_moment() {
    let halted = |contact_time: f32| {
        let mut p = params();
        p.ants.contact_time = contact_time;
        let mut sim = Simulation::new(corridor(), CELL, p, Some(SEED)).unwrap();
        let (mut halted, mut walking) = (0, 0);
        for _ in 0..(300.0 / DT) as usize {
            sim.step(DT);
            for ant in sim.ants() {
                halted += usize::from(is_halted(ant));
                walking += usize::from(!is_halted(ant));
            }
        }
        halted as f32 / (halted + walking) as f32
    };
    let (without, short, long) = (halted(0.0), halted(0.45), halted(1.5));
    assert!(without < 0.001, "{without}");
    assert!(short > 0.02, "{short}");
    assert!(long > short, "{short} {long}");
}

#[test]
fn a_lone_ant_never_stops() {
    let mut sim = colony(|p| {
        p.ants.count = 1;
        everyone_out(p);
    });
    for _ in 0..(300.0 / DT) as usize {
        sim.step(DT);
        assert!(!sim.ants().iter().any(is_halted));
    }
    assert!(sim.stats().delivered > 0);
}

#[test]
fn crowded_ants_lay_fewer_marks() {
    let trail = |crowded_marks: f32, seed: u64| {
        let mut p = params();
        p.ants.crowded_marks = crowded_marks;
        let mut sim = Simulation::new(corridor(), CELL, p, Some(seed)).unwrap();
        run(&mut sim, 200.0);
        let field = sim.trail();
        (0..50)
            .flat_map(|x| (0..20).map(move |y| Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * CELL))
            .map(|p| field.sample(p))
            .sum::<f32>()
    };
    // One run says little: 0.5 to 0.9 times the usual marks over 24 seeds, 0.7 on average.
    let total = |crowded_marks| (0..8).map(|seed| trail(crowded_marks, seed)).sum::<f32>();
    let (usual, fewer) = (total(1.0), total(0.2));
    assert!(fewer < 0.85 * usual, "{usual} {fewer}");
}

#[test]
fn a_food_source_has_limited_room() {
    let mut map = corridor();
    map.food[0].places = Some(5);
    let mut p = params();
    p.ants.drink_time = 30.0;
    let mut sim = Simulation::new(map, CELL, p, Some(SEED)).unwrap();
    let (mut most, mut turned_away) = (0, false);
    for _ in 0..(300.0 / DT) as usize {
        sim.step(DT);
        most = most.max(sim.ants().iter().filter(|a| a.is_drinking()).count());
        turned_away |= sim.ants().iter().any(|a| a.is_turned_away());
        for ant in sim.ants().iter().filter(|a| a.is_turned_away()) {
            assert!(ant.ignores_trail && !ant.is_following_route());
        }
    }
    assert_eq!(most, 5);
    assert!(turned_away);
}

#[test]
fn ants_that_try_fewer_places_leave_more_free() {
    let mean_drinking = |tries: u32| {
        let mut map = corridor();
        map.food[0].places = Some(10);
        map.food[0].amount = 100_000;
        let mut p = params();
        p.ants.place_tries = tries;
        let mut sim = Simulation::new(map, CELL, p, Some(SEED)).unwrap();
        run(&mut sim, 120.0);
        let steps = (600.0 / DT) as usize;
        let mut drinking = 0;
        for _ in 0..steps {
            sim.step(DT);
            drinking += sim.world().food[0].drinking as usize;
        }
        drinking as f32 / steps as f32
    };
    let (one, many) = (mean_drinking(1), mean_drinking(50));
    assert!(one > 0.0 && one < many, "{one} {many}");
}

#[test]
fn ants_without_a_place_go_home_or_look_elsewhere() {
    let turned_away = |turned_home: f32| {
        let mut map = corridor();
        map.food[0].places = Some(3);
        map.food[0].amount = 100_000;
        let mut p = params();
        p.ants.turned_home = turned_home;
        // Long enough for nobody to give up.
        p.ants.give_up_time = 10_000.0;
        let mut sim = Simulation::new(map, CELL, p, Some(SEED)).unwrap();
        let (mut looking, mut homing) = (false, false);
        for _ in 0..(300.0 / DT) as usize {
            sim.step(DT);
            looking |= sim.ants().iter().any(|a| a.is_turned_away());
            homing |= sim.ants().iter().any(|a| a.state == AntState::Homing);
        }
        (looking, homing)
    };
    assert_eq!(turned_away(0.0), (true, false));
    assert_eq!(turned_away(1.0), (false, true));
}

#[test]
fn room_depends_on_the_size_of_the_source() {
    let world = corridor().build(CELL).unwrap();
    let mut food = world.food[0].clone();
    // 75.4 mm around.
    food.drinking = 37;
    assert!(food.is_full(2.0));
    assert!(!food.is_full(1.0));
    assert!(!food.is_full(0.0), "no limit");
    food.places = Some(8);
    assert!(food.is_full(0.0), "the map decides");
    food.drinking = 7;
    assert!(!food.is_full(100.0));
    food.places = None;
    food.drinking = 0;
    assert!(!food.is_full(1000.0), "always room for one");
}

#[test]
fn crowding_settings_are_checked() {
    let wrong: [fn(&mut ForageParams); 7] = [
        |p| p.ants.contact_time = -1.0,
        |p| p.ants.contact_distance = 0.0,
        |p| p.ants.contact_distance = f32::NAN,
        |p| p.ants.crowded_marks = 1.5,
        |p| p.ants.push_chance = 1.5,
        |p| p.ants.push_width = -1.0,
        |p| p.ants.drinking_space = -1.0,
    ];
    for (index, edit) in wrong.iter().enumerate() {
        let mut p = params();
        edit(&mut p);
        assert!(p.validate().is_err(), "{index}");
    }
}

#[test]
fn edited_maps_keep_the_room_of_their_sources() {
    let mut map = corridor();
    map.food[0].places = Some(12);
    let sim = Simulation::new(map, CELL, params(), Some(SEED)).unwrap();
    let text = toml::to_string(&sim.edited_map("Copy")).unwrap();
    let copy: Map = toml::from_str(&text).unwrap();
    assert_eq!(copy.food[0].places, Some(12));
    let plain = Simulation::new(corridor(), CELL, params(), Some(SEED)).unwrap();
    let text = toml::to_string(&plain.edited_map("Copy")).unwrap();
    assert!(!text.contains("places"), "{text}");
}

#[test]
fn a_full_colony_sends_fewer_ants_and_unloads_slowly() {
    let mut ants = colony(|_| {}).params().ants.clone();
    assert_eq!(eagerness(0.0, &ants), 1.0);
    assert!((eagerness(1.0, &ants) - 0.18).abs() < 1e-6);
    assert_eq!(unload_time(0.0, &ants), 60.0);
    assert!((unload_time(0.5, &ants) - 120.0).abs() < 0.01);
    assert_eq!(unload_time(1.0, &ants), 600.0);
    ants.longest_unload = 0.0;
    assert_eq!(unload_time(1.0, &ants), 60.0, "never shorter than usual");
    ants.unload_time = 0.0;
    assert_eq!(unload_time(1.0, &ants), 0.0);
}

#[test]
fn food_fills_the_colony() {
    let mut sim = colony(|p| {
        p.ants.full_loads = 0.2;
        p.ants.digestion_days = 1e6;
    });
    assert_eq!(sim.fullness(), 0.0);
    let mut before = 0.0;
    while sim.stats().delivered < 50 {
        sim.step(0.05);
        assert!(sim.fullness() >= before && sim.time() < 7200.0);
        before = sim.fullness();
    }
    // 500 workers, 0.2 loads each: 100 loads.
    assert!((sim.fullness() - 0.5).abs() < 0.01, "{}", sim.fullness());
    while sim.stats().delivered < 110 {
        sim.step(0.05);
        assert!(sim.time() < 36_000.0);
    }
    assert!(sim.fullness() > 0.99 && sim.fullness() <= 1.0);
}

#[test]
fn a_full_colony_brings_less_food() {
    let delivered = |start: f32| {
        let mut sim = colony(|p| p.ants.start_fullness = start);
        run(&mut sim, 1800.0);
        sim.stats().delivered
    };
    let (starved, full) = (delivered(0.0), delivered(1.0));
    assert!(starved > 3 * full, "{starved} {full}");
}

#[test]
fn the_colony_gets_hungry_again() {
    let mut sim = colony(|p| {
        p.ants.start_fullness = 1.0;
        p.ants.scout_rate = 0.0;
        p.ants.digestion_days = 0.01;
    });
    // 864 s: the mean time of digestion.
    run(&mut sim, 864.0);
    assert!((sim.fullness() - 0.368).abs() < 0.01, "{}", sim.fullness());
    sim.reset();
    assert_eq!(sim.fullness(), 1.0);
}

#[test]
fn hunger_can_be_turned_off() {
    let mut sim = colony(|p| {
        p.ants.full_loads = 0.0;
        p.ants.start_fullness = 1.0;
    });
    run(&mut sim, 600.0);
    assert!(sim.stats().delivered > 0);
    assert_eq!(sim.fullness(), 0.0);
}

#[test]
fn hunger_settings_are_checked() {
    let wrong: [fn(&mut ForageParams); 5] = [
        |p| p.ants.full_loads = -1.0,
        |p| p.ants.start_fullness = 1.1,
        |p| p.ants.full_exits = f32::NAN,
        |p| p.ants.longest_unload = -1.0,
        |p| p.ants.digestion_days = 0.0,
    ];
    for (index, edit) in wrong.iter().enumerate() {
        let mut p = params();
        edit(&mut p);
        assert!(p.validate().is_err(), "{index}");
    }
}

#[test]
fn slow_digestion_is_not_lost_in_rounding() {
    let mut sim = colony(|p| {
        p.ants.count = 1;
        p.ants.start_fullness = 1.0;
        p.ants.scout_rate = 0.0;
        p.ants.digestion_days = 10.0;
    });
    // One hour out of ten days, by small steps.
    run(&mut sim, 3600.0);
    let left = (-1.0f32 / 240.0).exp();
    assert!((sim.fullness() - left).abs() < 1e-4, "{}", sim.fullness());
}

#[test]
fn a_run_set_aside_goes_on_as_if_nothing_happened() {
    let new = || Simulation::new(corridor(), CELL, params(), Some(5)).unwrap();
    let (mut kept, mut interrupted) = (new(), new());
    run(&mut kept, 60.0);
    run(&mut interrupted, 60.0);
    let past = interrupted.set_aside();
    assert_eq!(interrupted.time(), 0.0);
    assert!(interrupted.ants().is_empty());
    run(&mut interrupted, 10.0);
    interrupted.resume(past);
    assert_eq!(interrupted.time(), kept.time());
    run(&mut kept, 30.0);
    run(&mut interrupted, 30.0);
    assert_eq!(interrupted.stats(), kept.stats());
    let positions = |sim: &Simulation| sim.ants().iter().map(|a| a.position).collect::<Vec<_>>();
    assert_eq!(positions(&interrupted), positions(&kept));
}

/// Branches of `width` millimetres, on `sides` of the axis, between the nest and the food, in cells of 1 mm.
fn fork(width: f32, sides: &[f32]) -> Simulation {
    let mut map = map(r#"
        name = "Fork"
        width = 240.0
        height = 120.0
        nest = { position = [25.0, 60.0], radius = 12.0 }
        food = [{ position = [215.0, 60.0], radius = 12.0, amount = 100000 }]
    "#);
    let points = [
        [25.0, 60.0],
        [70.0, 60.0],
        [120.0, 89.0],
        [170.0, 60.0],
        [215.0, 60.0],
    ];
    let mut open = vec![];
    for &side in sides {
        let points = points.map(|[x, y]: [f32; 2]| Vec2::new(x, 60.0 + side * (y - 60.0)));
        open.extend(points.windows(2).map(|ends| Shape::Segment {
            from: ends[0],
            to: ends[1],
            width,
        }));
    }
    for x in [25.0, 215.0] {
        let center = Vec2::new(x, 60.0);
        open.push(Shape::Circle {
            center,
            radius: 20.0,
        });
    }
    let mut walls = Grid::covering(Vec2::new(240.0, 120.0), 1.0, false);
    for (x, y) in (0..240).flat_map(|x| (0..120).map(move |y| (x, y))) {
        let center = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
        *walls.get_mut(x, y) = !open.iter().any(|shape| shape.contains(center));
    }
    map.walls = vec![Shape::from_walls(&walls)];
    let mut p = params();
    p.ants.push_chance = 1.0;
    Simulation::new(map, 1.0, p, Some(SEED)).unwrap()
}

/// Steps `sim`, and tells where ants were when pushed, and where they were let go.
fn pushes(sim: &mut Simulation) -> Vec<(Vec2, Vec2)> {
    let mut starts = vec![None; 10_000];
    let mut pushes = vec![];
    for _ in 0..(200.0 / DT) as usize {
        sim.step(DT);
        for (start, ant) in starts.iter_mut().zip(sim.ants()) {
            assert!(!sim.world().is_blocked(ant.position));
            match (*start, ant.is_pushed()) {
                (None, true) => *start = Some(ant.position),
                (Some(from), false) => {
                    pushes.push((from, ant.position));
                    *start = None;
                }
                _ => {}
            }
        }
    }
    pushes
}

#[test]
fn ants_are_pushed_from_a_narrow_branch_to_the_other() {
    let sides = [1.0, -1.0];
    let mut narrow = pushes(&mut fork(5.0, &sides));
    // Some are still at the fork, on neither side.
    narrow.retain(|(from, _)| (from.y - 60.0).abs() > 2.5);
    let crossed = narrow
        .iter()
        .filter(|(from, to)| (from.y - 60.0) * (to.y - 60.0) < 0.0)
        .count();
    assert!(narrow.len() > 100, "{}", narrow.len());
    assert!(
        crossed * 10 > narrow.len() * 9,
        "{crossed} of {}",
        narrow.len()
    );
    // There is room to pass in wide ones: 1 to 5 % as many over 24 seeds.
    let wide = pushes(&mut fork(10.0, &sides)).len();
    assert!(wide * 10 < narrow.len(), "{wide} {}", narrow.len());
}

#[test]
fn nobody_is_pushed_without_another_branch() {
    let mut sim = fork(5.0, &[1.0]);
    assert!(pushes(&mut sim).is_empty());
    assert!(sim.stats().delivered > 0);
}

#[test]
fn acceptance_follows_the_measures() {
    let ants = params().ants;
    // Mean of urban and rural colonies, read on figure 1 of the study (see D-63).
    let measured = [
        (0.125, 0.12),
        (0.25, 0.28),
        (0.5, 0.55),
        (1.0, 0.76),
        (2.0, 0.88),
    ];
    for (sugar, share) in measured {
        let accepted = ants.acceptance(sugar, ants.usual_sugar);
        assert!((accepted - share).abs() < 0.03, "{sugar}: {accepted}");
    }
    // A starved colony takes anything; one used to poor food takes more of it.
    assert_eq!(ants.acceptance(0.1, 0.0), 1.0);
    assert!(ants.acceptance(0.1, 0.1) > 3.0 * ants.acceptance(0.1, 1.0));
}

/// Loads brought from poor food in ten minutes by a colony with this fullness.
fn poor_loads(start_fullness: f32, accepted_half: f32) -> u64 {
    let mut map = corridor();
    for food in &mut map.food {
        food.sugar = 0.1;
        food.amount = 100_000;
    }
    let mut p = params();
    p.ants.full_loads = 2.0;
    p.ants.start_fullness = start_fullness;
    p.ants.accepted_half = accepted_half;
    let mut sim = Simulation::new(map, CELL, p, Some(SEED)).unwrap();
    run(&mut sim, 600.0);
    sim.stats().delivered
}

#[test]
fn a_colony_used_to_better_food_refuses_poor_food() {
    // Half full of its usual food: with refusals, then without.
    let (refusing, taking_all) = (poor_loads(0.5, 0.45), poor_loads(0.5, 0.0));
    assert!(refusing > 0);
    assert!(2 * refusing < taking_all, "{refusing} of {taking_all}");
    // Starved, it takes most of what it finds.
    let (refusing, taking_all) = (poor_loads(0.0, 0.45), poor_loads(0.0, 0.0));
    assert!(3 * refusing > 2 * taking_all, "{refusing} of {taking_all}");
}
