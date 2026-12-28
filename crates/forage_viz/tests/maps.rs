//! Map catalog, saving, and switching maps in a headless app.

use std::path::PathBuf;
use std::time::Duration;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use forage_core::{Edit, Map, Vec2};
use forage_viz::config::AppConfig;
use forage_viz::maps::{self, MapSource, SaveError};
use forage_viz::maps_plugin::{MapCatalog, MapRequest, MapsPlugin};
use forage_viz::notify::{Level, Notification};
use forage_viz::simulation::{Sim, SimCommand, SimulationPlugin};

/// A fresh, empty directory under Cargo's temporary folder for integration tests.
fn temp_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The most recent notification sent to the HUD.
fn last_notification(app: &mut App) -> Notification {
    let mut messages = app.world_mut().resource_mut::<Messages<Notification>>();
    messages.drain().last().expect("a notification was sent")
}

/// Where the catalog entry at `index` comes from.
fn source(app: &App, index: usize) -> MapSource {
    app.world().resource::<MapCatalog>().entries[index]
        .source
        .clone()
}

#[test]
fn file_stems_are_safe() {
    assert_eq!(maps::file_stem("My Maze #2").as_deref(), Some("my_maze_2"));
    assert_eq!(maps::file_stem("  --é--  "), None);
    assert_eq!(maps::file_stem("a__b"), Some("a_b".into()));
}

#[test]
fn scan_lists_bundled_then_files_without_duplicates() {
    let dir = temp_dir("scan");
    std::fs::write(dir.join("maze.toml"), "not even toml").unwrap();
    std::fs::write(
        dir.join("zeta.toml"),
        toml::to_string(&Map::empty("Zeta", 100.0, 100.0, 5.0)).unwrap(),
    )
    .unwrap();
    std::fs::write(dir.join("broken.toml"), "oops").unwrap();
    std::fs::write(dir.join("notes.txt"), "ignored").unwrap();
    let entries = maps::scan(&dir);
    let labels: Vec<&str> = entries.iter().map(|e| e.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Double bridge",
            "Maze",
            "Open field",
            "Two sources",
            "Detour",
            "Garden",
            "Rooms",
            "broken.toml",
            "Zeta"
        ]
    );
    assert!(matches!(entries[1].source, MapSource::Bundled("maze")));
    let broken = entries.iter().find(|e| e.label == "broken.toml").unwrap();
    assert!(broken.load().is_err());
    assert_eq!(entries.last().unwrap().load().unwrap().name, "Zeta");
    assert_eq!(maps::scan(&dir.join("missing")).len(), maps::BUNDLED.len());
}

#[test]
fn save_never_overwrites() {
    let dir = temp_dir("save");
    let map = Map::empty("My map", 100.0, 100.0, 5.0);
    let path = maps::save(&map, &dir.join("nested")).unwrap();
    assert_eq!(path, dir.join("nested/my_map.toml"));
    assert_eq!(maps::load(&path.to_string_lossy()).unwrap(), map);
    assert!(matches!(
        maps::save(&map, &dir.join("nested")),
        Err(SaveError::Exists(_))
    ));
    let bundled = Map::empty("Maze", 100.0, 100.0, 5.0);
    assert!(matches!(
        maps::save(&bundled, &dir),
        Err(SaveError::Bundled(_))
    ));
    let unnamed = Map::empty("!!", 100.0, 100.0, 5.0);
    assert!(matches!(
        maps::save(&unnamed, &dir),
        Err(SaveError::EmptyName)
    ));
}

fn app(directory: PathBuf) -> App {
    let mut config = AppConfig::embedded().unwrap();
    config.maps.directory = directory;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .insert_resource(config.simulation.clone())
        .insert_resource(config.world)
        .insert_resource(config.render)
        .insert_resource(config.maps.clone())
        .insert_resource(Sim::from_config(&config).unwrap())
        .add_plugins((SimulationPlugin, MapsPlugin));
    app
}

fn request(app: &mut App, request: MapRequest) {
    app.world_mut().write_message(request);
    // One frame for the maps plugin, one for the simulation command.
    app.update();
    app.update();
}

#[test]
fn initial_map_is_selected_in_the_catalog() {
    let app = app(temp_dir("initial"));
    let catalog = app.world().resource::<MapCatalog>();
    assert_eq!(
        catalog.selected,
        Some(0),
        "double_bridge is the configured map"
    );
}

#[test]
fn loading_an_entry_switches_the_map_and_keeps_parameters() {
    let mut app = app(temp_dir("load"));
    let mut params = app.world().resource::<Sim>().params().clone();
    params.ants.count = 33;
    app.world_mut().write_message(SimCommand::SetParams(params));
    for _ in 0..5 {
        app.update();
    }
    let second = source(&app, 1);
    app.world_mut().write_message(MapRequest::Load(second));
    app.update();
    app.update();
    let sim = app.world().resource::<Sim>();
    assert_eq!(sim.map().name, "Maze");
    assert_eq!(sim.params().ants.count, 33);
    // Five frames came before; at most one after.
    let frame = 0.1 * AppConfig::embedded().unwrap().simulation.speed + 0.01;
    assert!(sim.time() <= frame, "restarted: {}", sim.time());
    assert_eq!(app.world().resource::<MapCatalog>().selected, Some(1));
}

#[test]
fn new_empty_then_save_then_reload() {
    let dir = temp_dir("roundtrip");
    let mut app = app(dir.clone());
    request(&mut app, MapRequest::NewEmpty);
    assert_eq!(app.world().resource::<Sim>().map().name, "Empty");
    assert_eq!(app.world().resource::<MapCatalog>().selected, None);

    let wall = Vec2::new(100.0, 100.0);
    app.world_mut()
        .write_message(SimCommand::Edit(Edit::PaintWalls {
            center: wall,
            radius: 10.0,
        }));
    app.world_mut()
        .write_message(SimCommand::Edit(Edit::AddFood {
            position: Vec2::new(700.0, 400.0),
            radius: 15.0,
            amount: 300,
            sugar: 1.0,
            places: None,
        }));
    app.update();
    request(&mut app, MapRequest::Save("Drawn".into()));
    let saved = last_notification(&mut app);
    assert_eq!(saved.level, Level::Info, "{saved:?}");
    let catalog = app.world().resource::<MapCatalog>().clone();
    let saved = catalog.selected.expect("the saved map is selected");
    assert_eq!(catalog.entries[saved].label, "Drawn");

    for index in [0, saved] {
        let map = source(&app, index);
        request(&mut app, MapRequest::Load(map));
    }
    assert!(!app.world().resource::<Sim>().has_unsaved_edits());
    let sim = app.world().resource::<Sim>();
    assert_eq!(sim.map().name, "Drawn");
    assert!(sim.world().is_blocked(wall));
    assert_eq!(sim.stats().remaining, 300);

    // Saving again under the same name is refused and reported.
    request(&mut app, MapRequest::Save("Drawn".into()));
    assert_eq!(last_notification(&mut app).level, Level::Error);
}

#[test]
fn broken_file_reports_an_error_and_keeps_the_map() {
    let dir = temp_dir("broken");
    std::fs::write(dir.join("broken.toml"), "oops").unwrap();
    let mut app = app(dir);
    let index = app.world().resource::<MapCatalog>().entries.len() - 1;
    let broken = source(&app, index);
    request(&mut app, MapRequest::Load(broken));
    assert_eq!(last_notification(&mut app).level, Level::Error);
    assert_eq!(app.world().resource::<Sim>().map().name, "Double bridge");
}

#[test]
fn a_map_too_large_to_draw_is_not_loaded() {
    let dir = temp_dir("large");
    let desert = Map::empty("Desert", 40_000.0, 500.0, 10.0);
    std::fs::write(dir.join("desert.toml"), toml::to_string(&desert).unwrap()).unwrap();
    let mut app = app(dir);
    let last = app.world().resource::<MapCatalog>().entries.len() - 1;
    let before = app.world().resource::<Sim>().map().name.clone();
    let desert = source(&app, last);
    request(&mut app, MapRequest::Load(desert));
    assert_eq!(last_notification(&mut app).level, Level::Error);
    assert_eq!(app.world().resource::<Sim>().map().name, before);
}
