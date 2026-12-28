//! Where ants walked, run headless.

use std::time::Duration;

use bevy::color::LinearRgba;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use forage_core::{AntState, Map};
use forage_viz::config::AppConfig;
use forage_viz::input::KeyboardCaptured;
use forage_viz::scene::traffic_pixel;
use forage_viz::simulation::{Sim, SimCommand, SimulationPlugin};
use forage_viz::traffic::{GroundLayer, Traffic, TrafficPlugin};

fn app() -> App {
    let mut config = AppConfig::embedded().unwrap();
    config.simulation.seed = Some(3);
    config.simulation.speed = 30.0;
    let sim = Sim::from_config(&config).unwrap();
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(config.keys)
        .insert_resource(config.world)
        .insert_resource(config.simulation)
        .insert_resource(sim)
        .add_plugins((SimulationPlugin, TrafficPlugin));
    app
}

fn send(app: &mut App, command: SimCommand) {
    app.world_mut().write_message(command);
    app.update();
}

fn total(app: &App) -> u64 {
    let traffic = app.world().resource::<Traffic>();
    let cells = traffic.entered().cells();
    assert_eq!(cells.iter().max(), Some(&traffic.most()));
    cells.iter().map(|&n| u64::from(n)).sum()
}

#[test]
fn every_step_is_counted_once() {
    let mut app = app();
    send(&mut app, SimCommand::SetPaused(true));
    let mut expected = 0;
    for _ in 0..3000 {
        send(&mut app, SimCommand::Step);
        let sim = app.world().resource::<Sim>();
        let grid = sim.trail().grid();
        expected += sim
            .ants()
            .iter()
            .filter(|a| a.state != AntState::Resting)
            .filter(|a| grid.cell_at(a.position) != grid.cell_at(a.pose_at(0.0).0))
            .count() as u64;
    }
    assert!(expected > 100, "{expected}");
    assert_eq!(total(&app), expected);
}

#[test]
fn speed_does_not_change_the_counts() {
    let count = |speed: f64| {
        let mut app = app();
        app.update();
        send(&mut app, SimCommand::SetSpeed(speed));
        while app.world().resource::<Sim>().time() < 300.0 {
            app.update();
        }
        (app.world().resource::<Sim>().time(), total(&app))
    };
    let (slow, fast) = (count(30.0), count(60.0));
    let rate = |(time, total): (f64, u64)| total as f64 / time;
    assert!(slow.1 > 100);
    assert!(
        (rate(slow) / rate(fast) - 1.0).abs() < 0.1,
        "{slow:?} {fast:?}"
    );
}

#[test]
fn restarts_and_maps_start_from_zero() {
    let mut app = app();
    (0..100).for_each(|_| app.update());
    send(&mut app, SimCommand::SetPaused(true));
    let before = total(&app);
    assert!(before > 0);
    send(&mut app, SimCommand::Reset);
    assert_eq!(total(&app), 0);
    // Both the run and its counts come back.
    send(&mut app, SimCommand::ResumeRun);
    assert_eq!(total(&app), before);
    let map = Map::empty("Other", 100.0, 80.0, 10.0);
    send(&mut app, SimCommand::LoadMap(map));
    assert_eq!(total(&app), 0);
    let grid = app.world().resource::<Sim>().trail().grid();
    let entered = app.world().resource::<Traffic>().entered();
    assert_eq!(
        (grid.width(), grid.height()),
        (entered.width(), entered.height())
    );
}

#[test]
fn the_key_goes_through_the_layers() {
    let mut app = app();
    let key = app
        .world()
        .resource::<forage_viz::config::KeysConfig>()
        .ground_layer;
    let press = |app: &mut App| {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        keys.press(key);
        app.update();
        *app.world().resource::<GroundLayer>()
    };
    assert_eq!(press(&mut app), GroundLayer::Traffic);
    assert_eq!(press(&mut app), GroundLayer::Nothing);
    assert_eq!(press(&mut app), GroundLayer::Trail);
    app.insert_resource(KeyboardCaptured(true));
    assert_eq!(press(&mut app), GroundLayer::Trail);
}

#[test]
fn busier_cells_are_more_opaque() {
    let alpha = |entered| traffic_pixel(entered, 1000, LinearRgba::WHITE, 2.0, 0.6)[3];
    assert_eq!(alpha(0), 0);
    assert!(alpha(1) > 0);
    assert!(alpha(1) < alpha(10) && alpha(10) < alpha(1000));
    assert_eq!(alpha(1000), 153);
}
