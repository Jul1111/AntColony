//! Keyboard shortcuts.

use aco_viz::config::{AppConfig, ConfigPlugin, KeysConfig};
use aco_viz::input::{InputPlugin, KeyboardCaptured};
use aco_viz::simulation::{Simulation, SimulationPlugin};
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

fn app() -> App {
    let mut config = AppConfig::embedded().unwrap();
    config.colony.seed = Some(1);
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .init_resource::<ButtonInput<KeyCode>>()
        .add_plugins(ConfigPlugin::new(config))
        .add_plugins((SimulationPlugin, InputPlugin));
    app.update();
    app
}

#[test]
fn configured_key_moves_the_colony_one_step() {
    let mut app = app();
    let key = app.world().resource::<KeysConfig>().step;
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    let ants = app.world().resource::<Simulation>().colony().ants();
    assert_eq!(ants[0].path().len(), 2);
}

#[test]
fn shortcuts_are_ignored_while_the_ui_captures_the_keyboard() {
    let mut app = app();
    app.world_mut().insert_resource(KeyboardCaptured(true));
    let key = app.world().resource::<KeysConfig>().step;
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    let ants = app.world().resource::<Simulation>().colony().ants();
    assert_eq!(ants[0].path().len(), 1);
}
