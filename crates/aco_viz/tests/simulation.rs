//! Simulation clock, commands and scene transform.

use aco_core::{Bounds, Point};
use aco_viz::config::{AppConfig, ConfigPlugin, PanelSide};
use aco_viz::render::SceneTransform;
use aco_viz::simulation::{SimCommand, SimPhase, Simulation, SimulationPlugin};
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

fn config() -> AppConfig {
    let mut config = AppConfig::embedded().unwrap();
    config.colony.seed = Some(1);
    config.simulation.start_paused = true;
    config
}

/// Headless app with the simulation only (no window, no rendering).
fn headless(config: AppConfig) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .add_plugins(ConfigPlugin::new(config))
        .add_plugins(SimulationPlugin);
    app.update();
    app
}

fn send(app: &mut App, command: SimCommand) {
    app.world_mut().write_message(command);
    app.update();
}

fn iteration(app: &App) -> u64 {
    app.world().resource::<Simulation>().colony().iteration()
}

fn moves_made(app: &App) -> usize {
    app.world().resource::<Simulation>().colony().ants()[0]
        .path()
        .len()
        - 1
}

#[test]
fn clock_runs_whole_steps_and_keeps_the_fraction() {
    let config = config();
    let mut sim = Simulation::new(config.instance_config(), config.colony_params(), 10.0).unwrap();
    assert_eq!(sim.advance_clock(0.25, 50), 2);
    assert!((sim.clock_fraction() - 0.5).abs() < 1e-6);
    assert_eq!(sim.advance_clock(0.05, 50), 1);
    assert!(sim.clock_fraction().abs() < 1e-6);
}

#[test]
fn clock_caps_steps_per_frame_and_drops_the_backlog() {
    let config = config();
    let mut sim =
        Simulation::new(config.instance_config(), config.colony_params(), 1000.0).unwrap();
    assert_eq!(sim.advance_clock(1.0, 50), 50);
    assert!(sim.clock_fraction() < 1.0);
}

#[test]
fn step_command_advances_one_move_while_paused() {
    let mut app = headless(config());
    assert_eq!(moves_made(&app), 0);
    send(&mut app, SimCommand::Step);
    assert_eq!(moves_made(&app), 1);
}

#[test]
fn toggle_pause_switches_phase() {
    let mut app = headless(config());
    send(&mut app, SimCommand::TogglePause);
    app.update();
    assert_eq!(
        *app.world().resource::<State<SimPhase>>().get(),
        SimPhase::Running
    );
    send(&mut app, SimCommand::TogglePause);
    app.update();
    assert_eq!(
        *app.world().resource::<State<SimPhase>>().get(),
        SimPhase::Paused
    );
}

#[test]
fn reaching_max_iterations_finishes_the_run() {
    let mut config = config();
    config.simulation.max_iterations = Some(1);
    let cities = config.instance_config().node_count();
    let mut app = headless(config);
    for _ in 0..cities {
        send(&mut app, SimCommand::Step);
    }
    app.update();
    assert_eq!(iteration(&app), 1);
    assert_eq!(
        *app.world().resource::<State<SimPhase>>().get(),
        SimPhase::Finished
    );

    // Reset leaves the finished state.
    send(&mut app, SimCommand::Reset);
    app.update();
    assert_eq!(iteration(&app), 0);
    assert_eq!(
        *app.world().resource::<State<SimPhase>>().get(),
        SimPhase::Paused
    );
}

#[test]
fn new_instance_bumps_the_generation() {
    let mut app = headless(config());
    send(&mut app, SimCommand::NewInstance);
    assert_eq!(
        app.world().resource::<Simulation>().instance_generation(),
        1
    );
}

#[test]
fn invalid_params_leave_the_colony_untouched() {
    let mut app = headless(config());
    let mut params = app
        .world()
        .resource::<Simulation>()
        .colony()
        .params()
        .clone();
    let before = params.clone();
    params.evaporation = 7.0;
    send(&mut app, SimCommand::SetParams(params));
    assert_eq!(
        app.world().resource::<Simulation>().colony().params(),
        &before
    );
}

#[test]
fn scene_transform_fits_bounds_beside_the_panel() {
    let config = config();
    let mut ui = config.ui.clone();
    let mut render = config.render.clone();
    ui.panel_side = PanelSide::Right;
    ui.panel_width = 200.0;
    render.padding = 0.0;
    let bounds = Bounds {
        min: Point::new(0.0, 0.0),
        max: Point::new(100.0, 100.0),
    };
    // 1000x600 window, 200 px panel on the right: free area 800x600, centred at x = -100.
    let t = SceneTransform::fit(bounds, Vec2::new(1000.0, 600.0), &ui, &render);
    assert_eq!(t.to_screen(Point::new(50.0, 50.0)), Vec2::new(-100.0, 0.0));
    // Height is the limiting side: 100 world units -> 600 px.
    assert_eq!(
        t.to_screen(Point::new(50.0, 100.0)),
        Vec2::new(-100.0, 300.0)
    );
}

fn city_count(app: &App) -> usize {
    app.world()
        .resource::<Simulation>()
        .colony()
        .instance()
        .len()
}

#[test]
fn set_layout_generates_cities_with_the_new_layout() {
    let mut app = headless(config());
    let layout = aco_core::InstanceConfig::Circle {
        count: 7,
        radius: 10.0,
    };
    send(&mut app, SimCommand::SetLayout(layout.clone()));
    assert_eq!(city_count(&app), 7);
    let simulation = app.world().resource::<Simulation>();
    assert_eq!(simulation.layout(), &layout);
    assert_eq!(simulation.instance_generation(), 1);
    assert_eq!(simulation.colony().iteration(), 0);

    // "New cities" keeps the layout.
    send(&mut app, SimCommand::NewInstance);
    assert_eq!(city_count(&app), 7);
}

#[test]
fn invalid_layout_keeps_the_current_cities() {
    let mut app = headless(config());
    let before = city_count(&app);
    let layout = aco_core::InstanceConfig::Circle {
        count: 1,
        radius: 10.0,
    };
    send(&mut app, SimCommand::SetLayout(layout));
    assert_eq!(city_count(&app), before);
    assert_eq!(
        app.world().resource::<Simulation>().instance_generation(),
        0
    );
}
