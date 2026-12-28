//! Map loading and the simulation plugin, run headless.

use std::time::Duration;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use forage_viz::config::AppConfig;
use forage_viz::maps::{self, MapError};
use forage_viz::simulation::{Sim, SimCommand, SimulationPlugin};
use forage_viz::StartupError;

#[test]
fn every_bundled_map_loads_and_builds() {
    let config = AppConfig::embedded().unwrap();
    for name in maps::bundled_names() {
        let map = maps::load(name).unwrap_or_else(|e| panic!("{name}: {e}"));
        map.build(config.world.cell_size)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
    }
}

#[test]
fn unknown_map_name_lists_the_bundled_maps() {
    let error = maps::load("nowhere").unwrap_err();
    assert!(matches!(error, MapError::Unknown(_)));
    assert!(error.to_string().contains("double_bridge"), "{error}");
}

#[test]
fn map_file_is_loaded_from_its_path() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../maps/maze.toml");
    assert_eq!(maps::load(path).unwrap().name, "Maze");
    assert!(matches!(
        maps::load("missing/map.toml"),
        Err(MapError::Io { .. })
    ));
}

#[test]
fn unknown_map_stops_the_startup() {
    let mut config = AppConfig::embedded().unwrap();
    config.simulation.map = "unknown".into();
    assert!(matches!(
        Sim::from_config(&config),
        Err(StartupError::Map(MapError::Unknown(_)))
    ));
}

fn headless_app(config: &AppConfig) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .insert_resource(config.simulation.clone())
        .insert_resource(config.world)
        .insert_resource(Sim::from_config(config).unwrap())
        .add_plugins(SimulationPlugin);
    app
}

#[test]
fn plugin_steps_the_simulation_at_the_fixed_rate() {
    let config = AppConfig::embedded().unwrap();
    let mut app = headless_app(&config);
    for _ in 0..11 {
        app.update();
    }
    // 10 frames of 100 ms after the first update: 1 s, at the initial speed.
    let time = app.world().resource::<Sim>().time();
    let expected = config.simulation.speed;
    assert!((time - expected).abs() < 0.1, "simulated {time} s");
    assert!(!app.world().resource::<Sim>().ants().is_empty());
}

#[test]
fn start_paused_keeps_the_simulation_still() {
    let mut config = AppConfig::embedded().unwrap();
    config.simulation.start_paused = true;
    let mut app = headless_app(&config);
    for _ in 0..5 {
        app.update();
    }
    assert_eq!(app.world().resource::<Sim>().time(), 0.0);
}

fn send(app: &mut App, command: SimCommand) {
    app.world_mut().write_message(command);
    app.update();
}

#[test]
fn commands_pause_step_and_reset() {
    let config = AppConfig::embedded().unwrap();
    let mut app = headless_app(&config);
    for _ in 0..6 {
        app.update();
    }
    send(&mut app, SimCommand::TogglePause);
    assert!(app.world().resource::<Time<Virtual>>().is_paused());
    let paused_at = app.world().resource::<Sim>().time();
    app.update();
    assert_eq!(app.world().resource::<Sim>().time(), paused_at);

    send(&mut app, SimCommand::Step);
    let stepped = app.world().resource::<Sim>().time() - paused_at;
    assert!(
        (stepped - 1.0 / config.simulation.ticks_per_second).abs() < 1e-6,
        "{stepped}"
    );

    let seed = app.world().resource::<Sim>().seed();
    send(&mut app, SimCommand::Reset);
    assert_eq!(app.world().resource::<Sim>().time(), 0.0);
    assert_eq!(app.world().resource::<Sim>().seed(), seed);
}

#[test]
fn commands_change_speed_and_parameters() {
    let config = AppConfig::embedded().unwrap();
    let mut app = headless_app(&config);
    send(&mut app, SimCommand::SetSpeed(4.0));
    assert_eq!(
        app.world().resource::<Time<Virtual>>().relative_speed_f64(),
        4.0
    );

    let mut params = config.forage_params();
    params.ants.count = 7;
    send(&mut app, SimCommand::SetParams(params.clone()));
    assert_eq!(app.world().resource::<Sim>().params(), &params);

    params.ants.speed = -1.0;
    send(&mut app, SimCommand::SetParams(params));
    assert_eq!(
        app.world().resource::<Sim>().params().ants.count,
        7,
        "invalid params are ignored"
    );
}

#[test]
fn step_is_ignored_while_running() {
    let config = AppConfig::embedded().unwrap();
    let mut app = headless_app(&config);
    app.update();
    let before = app.world().resource::<Sim>().time();
    send(&mut app, SimCommand::Step);
    let after = app.world().resource::<Sim>().time();
    // Only the normal 100 ms frame elapsed.
    let expected = 0.1 * config.simulation.speed;
    assert!(
        (after - before - expected).abs() < 0.02,
        "{}",
        after - before
    );
}

#[test]
fn edit_and_revert_commands_reach_the_simulation() {
    let config = AppConfig::embedded().unwrap();
    let mut app = headless_app(&config);
    let free = forage_core::Vec2::new(100.0, 450.0);
    assert!(!app.world().resource::<Sim>().world().is_blocked(free));
    send(
        &mut app,
        SimCommand::Edit(forage_core::Edit::PaintWalls {
            center: free,
            radius: 10.0,
        }),
    );
    assert!(app.world().resource::<Sim>().world().is_blocked(free));
    // Invalid edits are logged and ignored.
    send(
        &mut app,
        SimCommand::Edit(forage_core::Edit::MoveNest { position: free }),
    );
    assert_ne!(app.world().resource::<Sim>().world().nest.position, free);
    send(&mut app, SimCommand::RevertMap);
    assert!(!app.world().resource::<Sim>().world().is_blocked(free));
}

#[test]
fn fastest_speed_is_really_reached() {
    let config = AppConfig::embedded().unwrap();
    let fastest = config.ui.sliders.speed_multiplier.max;
    let mut app = headless_app(&config);
    app.update();
    send(&mut app, SimCommand::SetSpeed(fastest));
    let before = app.world().resource::<Sim>().time();
    for _ in 0..5 {
        app.update();
    }
    let simulated = app.world().resource::<Sim>().time() - before;
    assert!((simulated - 0.5 * fastest).abs() < 0.1, "{simulated} s");
}

#[test]
fn a_restart_can_be_undone() {
    use forage_viz::simulation::PreviousRun;
    let config = AppConfig::embedded().unwrap();
    let mut app = headless_app(&config);
    app.add_plugins(forage_viz::stats::StatsPlugin)
        .insert_resource(config.stats);
    for _ in 0..30 {
        app.update();
    }
    send(&mut app, SimCommand::SetPaused(true));
    let time = |app: &App| app.world().resource::<Sim>().time();
    let samples = |app: &App| {
        let history = app.world().resource::<forage_viz::stats::StatsHistory>();
        history.samples().len()
    };
    app.update();
    let (before, seed) = (time(&app), app.world().resource::<Sim>().seed());
    let charted = samples(&app);
    assert!(
        before > 10.0 && charted > 2,
        "{before} s, {charted} samples"
    );
    // Twice in a row: the first run comes back, not the empty one.
    for command in [SimCommand::NewSeed, SimCommand::Reset] {
        send(&mut app, command);
        app.update();
        assert_eq!(time(&app), 0.0);
        assert!(samples(&app) <= 1);
    }
    send(&mut app, SimCommand::ResumeRun);
    app.update();
    assert_eq!(time(&app), before);
    assert_eq!(app.world().resource::<Sim>().seed(), seed);
    assert_eq!(samples(&app), charted);
    // Not after an edit, nor when a map starts.
    let position = app.world().resource::<Sim>().world().nest.position;
    let edit = forage_core::Edit::MoveNest { position };
    for command in [SimCommand::Edit(edit), SimCommand::Start] {
        send(&mut app, SimCommand::Reset);
        assert!(app.world().resource::<PreviousRun>().0.is_some());
        send(&mut app, command);
        assert!(app.world().resource::<PreviousRun>().0.is_none());
    }
}

#[test]
fn the_end_of_the_food_is_told_once() {
    use forage_viz::notify::Notification;
    let mut config = AppConfig::embedded().unwrap();
    config.simulation.map = "open_field".into();
    config.simulation.speed = 120.0;
    config.ants.full_loads = 0.0;
    let mut app = headless_app(&config);
    let mut told = Vec::new();
    let mut left = 1500;
    while left > 0 {
        left -= 1;
        app.update();
        let mut messages = app.world_mut().resource_mut::<Messages<Notification>>();
        let new: Vec<_> = messages.drain().map(|n| n.text).collect();
        if !new.is_empty() {
            // Long enough to see it told again.
            left = left.min(20);
        }
        told.extend(new);
    }
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].starts_with("No food left after "), "{told:?}");
}

#[test]
fn a_map_too_large_to_draw_is_refused() {
    let config = AppConfig::embedded().unwrap();
    let check = |width: f32, height: f32| {
        let map = forage_core::Map::empty("Desert", width, height, 10.0);
        maps::check_size(&map, config.world.cell_size, &config.render)
    };
    assert!(check(1000.0, 700.0).is_ok());
    for (width, height) in [(40_000.0, 500.0), (500.0, 40_000.0), (f32::INFINITY, 500.0)] {
        let error = check(width, height).unwrap_err().to_string();
        assert!(error.contains("`Desert` is too large"), "{error}");
    }
}
