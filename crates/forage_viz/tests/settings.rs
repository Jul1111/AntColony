//! Settings remembered between sessions, run headless.

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use forage_viz::config::{AppConfig, EditTool};
use forage_viz::editor::EditorState;
use forage_viz::scene::ActivePalette;
use forage_viz::settings::{ResetSettings, Settings, SettingsPlugin};
use forage_viz::simulation::{Sim, SimulationPlugin};

/// Path of a settings file that does not exist yet, in a fresh directory.
fn temp_file(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("settings_{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("settings.toml")
}

fn session(file: &Path) -> App {
    let mut config = AppConfig::embedded().unwrap();
    config.settings.file = file.to_path_buf();
    let sim = Sim::from_config(&config).unwrap();
    let active = ActivePalette::from_config(&config.theme, &config.render);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(EditorState::from(config.editor))
        .insert_resource(active)
        .insert_resource(sim)
        .insert_resource(config.ui)
        .insert_resource(config.theme)
        .insert_resource(config.render)
        .insert_resource(config.editor)
        .insert_resource(config.world)
        .insert_resource(config.settings)
        .insert_resource(config.simulation)
        .add_plugins((SimulationPlugin, SettingsPlugin));
    for _ in 0..3 {
        app.update();
    }
    app
}

fn quit(mut app: App) {
    app.world_mut().write_message(AppExit::Success);
    app.update();
}

fn speed(app: &App) -> f64 {
    app.world().resource::<Time<Virtual>>().relative_speed_f64()
}

#[test]
fn nothing_is_written_without_a_change() {
    let file = temp_file("untouched");
    quit(session(&file));
    assert!(!file.exists());
}

#[test]
fn choices_come_back_and_can_be_reset() {
    let file = temp_file("round_trip");
    let mut app = session(&file);
    app.world_mut().resource_mut::<ActivePalette>().glow = 0.25;
    app.world_mut().resource_mut::<ActivePalette>().palette.name = "Mine · 1".into();
    app.world_mut().resource_mut::<EditorState>().tool = EditTool::Food;
    app.world_mut()
        .resource_mut::<Time<Virtual>>()
        .set_relative_speed_f64(2.0);
    quit(app);
    let written = Settings::load(&file).unwrap();
    assert_eq!(written.brush_radius, None, "unchanged values are left out");

    let mut app = session(&file);
    let active = app.world().resource::<ActivePalette>();
    assert_eq!(
        (active.glow, active.palette.name.as_str()),
        (0.25, "Mine · 1")
    );
    assert_eq!(app.world().resource::<EditorState>().tool, EditTool::Food);
    assert_eq!(speed(&app), 2.0);

    app.world_mut().write_message(ResetSettings);
    app.update();
    app.update();
    assert_eq!(speed(&app), 10.0);
    quit(app);
    assert_eq!(Settings::load(&file).unwrap(), Settings::default());
}

#[test]
fn out_of_range_values_are_clamped() {
    let file = temp_file("range");
    std::fs::write(&file, "glow = 7.0\nspeed = 1000.0\nbrush_radius = nan\n").unwrap();
    let app = session(&file);
    assert_eq!(app.world().resource::<ActivePalette>().glow, 1.0);
    assert_eq!(speed(&app), 120.0);
    assert_eq!(app.world().resource::<EditorState>().brush_radius, 12.0);
}

#[test]
fn broken_file_is_ignored_and_kept() {
    let file = temp_file("broken");
    std::fs::write(&file, "oops").unwrap();
    let mut app = session(&file);
    app.world_mut().resource_mut::<ActivePalette>().glow = 0.25;
    quit(app);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "oops");
}
