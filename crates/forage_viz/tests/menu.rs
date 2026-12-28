//! Home screen, pause menu and unsaved edits, run headless.

use std::path::PathBuf;

use bevy::prelude::*;
use bevy::window::WindowCloseRequested;
use forage_core::{Edit, Vec2};
use forage_viz::config::AppConfig;
use forage_viz::input::KeyboardCaptured;
use forage_viz::maps::MapSource;
use forage_viz::maps_plugin::{MapRequest, MapsPlugin};
use forage_viz::menu::{Leave, Menu, MenuPlugin, MenuRequest, Page, Screen};
use forage_viz::simulation::{Sim, SimCommand, SimulationPlugin};

const WALL: Vec2 = Vec2::new(60.0, 60.0);

/// The application without window, saving maps in a fresh directory.
fn app(name: &str, change: fn(&mut AppConfig)) -> App {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("menu_{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut config = AppConfig::embedded().unwrap();
    config.maps.directory = dir;
    config.simulation.map = "open_field".into();
    change(&mut config);
    let sim = Sim::from_config(&config).unwrap();
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(config.ui)
        .insert_resource(config.keys)
        .insert_resource(config.maps)
        .insert_resource(config.world)
        .insert_resource(config.render)
        .insert_resource(config.simulation)
        .insert_resource(sim)
        .add_plugins((SimulationPlugin, MapsPlugin, MenuPlugin));
    settle(&mut app);
    app
}

/// Lets messages travel between the plugins, whatever their order.
fn settle(app: &mut App) {
    for _ in 0..5 {
        app.update();
    }
}

fn send<M: Message>(app: &mut App, message: M) {
    app.world_mut().write_message(message);
    settle(app);
}

fn menu(app: &App) -> &Menu {
    app.world().resource::<Menu>()
}

fn sim(app: &App) -> &Sim {
    app.world().resource::<Sim>()
}

fn paused(app: &App) -> bool {
    app.world().resource::<Time<Virtual>>().is_paused()
}

fn paint(app: &mut App) {
    let edit = Edit::PaintWalls {
        center: WALL,
        radius: 10.0,
    };
    send(app, SimCommand::Edit(edit));
    assert!(sim(app).has_unsaved_edits());
}

fn maze() -> MenuRequest {
    MenuRequest::Leave(Leave::Load(MapSource::Bundled("maze")))
}

#[test]
fn colony_lives_behind_the_home_screen() {
    let mut app = app("home", |c| c.simulation.start_paused = true);
    assert_eq!(menu(&app).screen, Screen::Home);
    assert!(!paused(&app));
    send(&mut app, MenuRequest::Play);
    assert_eq!(menu(&app).screen, Screen::Playing);
    assert!(paused(&app), "start_paused applies to the game");
}

#[test]
fn home_screen_can_be_skipped() {
    let app = app("no_home", |c| c.ui.menu.show_home = false);
    assert!(!menu(&app).is_open());
}

#[test]
fn pause_menu_gives_back_the_previous_state() {
    let mut app = app("resume", |c| c.ui.menu.show_home = false);
    for was_paused in [false, true] {
        send(&mut app, SimCommand::SetPaused(was_paused));
        send(&mut app, MenuRequest::Open);
        assert_eq!(menu(&app).screen, Screen::Paused);
        assert!(paused(&app));
        send(&mut app, MenuRequest::Resume);
        assert_eq!(menu(&app).screen, Screen::Playing);
        assert_eq!(paused(&app), was_paused);
    }
}

fn press_menu_key(app: &mut App) {
    let key = AppConfig::embedded().unwrap().keys.menu;
    press_key(app, key);
}

fn press_key(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    // Bevy's input plugin, absent here, does this every frame.
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    settle(app);
}

#[test]
fn menu_key_opens_goes_back_and_resumes() {
    let mut app = app("key", |c| c.ui.menu.show_home = false);
    app.world_mut().resource_mut::<KeyboardCaptured>().0 = true;
    press_menu_key(&mut app);
    assert!(!menu(&app).is_open(), "a text field keeps the key");
    app.world_mut().resource_mut::<KeyboardCaptured>().0 = false;
    press_menu_key(&mut app);
    assert_eq!(menu(&app).screen, Screen::Paused);
    send(&mut app, MenuRequest::Show(Page::Look));
    press_menu_key(&mut app);
    assert_eq!(menu(&app).page, Page::Root);
    press_menu_key(&mut app);
    assert_eq!(menu(&app).screen, Screen::Playing);
}

#[test]
fn chosen_map_is_played() {
    let mut app = app("load", |_| ());
    send(&mut app, MenuRequest::Show(Page::Maps));
    send(&mut app, maze());
    assert_eq!(sim(&app).map().name, "Maze");
    assert_eq!(menu(&app).screen, Screen::Playing);
}

#[test]
fn unreadable_map_leaves_the_menu_open() {
    let mut app = app("unreadable", |c| {
        std::fs::write(c.maps.directory.join("broken.toml"), "oops").unwrap();
    });
    let path = app
        .world()
        .resource::<forage_viz::config::MapsConfig>()
        .directory
        .join("broken.toml");
    send(
        &mut app,
        MenuRequest::Leave(Leave::Load(MapSource::File(path))),
    );
    assert_eq!(menu(&app).screen, Screen::Home);
    assert_eq!(sim(&app).map().name, "Open field");
}

#[test]
fn edited_map_is_kept_until_the_user_decides() {
    let mut app = app("confirm", |c| c.ui.menu.show_home = false);
    paint(&mut app);
    send(&mut app, maze());
    assert!(menu(&app).pending.is_some());
    assert_eq!(sim(&app).map().name, "Open field");
    send(&mut app, MenuRequest::Cancel);
    assert!(!menu(&app).is_open());
    assert!(sim(&app).world().is_blocked(WALL));
    send(&mut app, maze());
    send(&mut app, MenuRequest::Discard);
    assert_eq!(sim(&app).map().name, "Maze");
    assert!(!menu(&app).is_open());
}

#[test]
fn saving_from_the_confirmation_continues() {
    let mut app = app("save", |c| c.ui.menu.show_home = false);
    paint(&mut app);
    send(&mut app, MenuRequest::Leave(Leave::MainMenu));
    // A refused name keeps the dialog open.
    send(&mut app, MapRequest::Save("maze".into()));
    assert!(menu(&app).pending.is_some());
    send(&mut app, MapRequest::Save("Mine".into()));
    assert_eq!(menu(&app).pending, None);
    assert_eq!(menu(&app).screen, Screen::Home);
    assert!(sim(&app).world().is_blocked(WALL));
}

#[test]
fn discarding_to_the_home_screen_reverts_the_map() {
    let mut app = app("discard_home", |c| c.ui.menu.show_home = false);
    paint(&mut app);
    send(&mut app, MenuRequest::Open);
    send(&mut app, MenuRequest::Leave(Leave::MainMenu));
    send(&mut app, MenuRequest::Discard);
    assert_eq!(menu(&app).screen, Screen::Home);
    assert!(!sim(&app).world().is_blocked(WALL));
    assert!(!paused(&app));
}

#[test]
fn discarding_after_a_save_goes_back_to_the_saved_map() {
    let mut app = app("discard_saved", |c| c.ui.menu.show_home = false);
    paint(&mut app);
    send(&mut app, MapRequest::Save("Mine".into()));
    assert!(!sim(&app).has_unsaved_edits());
    assert_eq!(sim(&app).map().name, "Mine", "shown on the home screen");
    let later = Vec2::new(200.0, 60.0);
    let edit = Edit::PaintWalls {
        center: later,
        radius: 10.0,
    };
    send(&mut app, SimCommand::Edit(edit));
    send(&mut app, MenuRequest::Leave(Leave::MainMenu));
    send(&mut app, MenuRequest::Discard);
    // The catalog shows the saved map as the current one.
    assert!(sim(&app).world().is_blocked(WALL), "the saved wall is lost");
    assert!(!sim(&app).world().is_blocked(later));
}

#[test]
fn quit_closes_the_application() {
    let mut app = app("quit", |_| ());
    app.world_mut()
        .write_message(MenuRequest::Leave(Leave::Quit));
    app.update();
    assert_eq!(app.should_exit(), Some(AppExit::Success));
}

#[test]
fn help_opens_from_the_simulation_and_goes_back() {
    let mut app = app("help", |c| c.ui.menu.show_home = false);
    let help = AppConfig::embedded().unwrap().keys.help;
    press_key(&mut app, help);
    assert_eq!(menu(&app).screen, Screen::Paused);
    assert_eq!(menu(&app).page, Page::Controls);
    assert!(paused(&app));
    press_key(&mut app, help);
    assert_eq!(menu(&app).screen, Screen::Playing);
    assert!(!paused(&app));
}

#[test]
fn a_page_goes_back_to_where_it_was_opened() {
    let mut app = app("direct", |c| c.ui.menu.show_home = false);
    send(&mut app, SimCommand::SetPaused(true));
    send(&mut app, MenuRequest::Show(Page::Maps));
    press_menu_key(&mut app);
    assert_eq!(menu(&app).screen, Screen::Playing);
    assert!(paused(&app), "it was paused before");
    // From the pause menu, back to the pause menu.
    send(&mut app, MenuRequest::Open);
    send(&mut app, MenuRequest::Show(Page::Maps));
    press_menu_key(&mut app);
    assert_eq!(menu(&app).screen, Screen::Paused);
    assert_eq!(menu(&app).page, Page::Root);
}

#[test]
fn closing_the_window_asks_about_unsaved_edits() {
    let mut app = app("close", |c| c.ui.menu.show_home = false);
    paint(&mut app);
    let window = Entity::PLACEHOLDER;
    send(&mut app, WindowCloseRequested { window });
    assert_eq!(menu(&app).pending, Some(Leave::Quit));
    assert_eq!(app.should_exit(), None);
    // Closing again changes nothing: the question is still there.
    send(&mut app, WindowCloseRequested { window });
    assert_eq!(menu(&app).pending, Some(Leave::Quit));
    app.world_mut().write_message(MenuRequest::Discard);
    app.update();
    assert_eq!(app.should_exit(), Some(AppExit::Success));
}
