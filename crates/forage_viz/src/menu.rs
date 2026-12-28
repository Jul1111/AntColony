//! Home screen and pause menu: which screen is shown, and what leaving a map does.
//!
//! The UI draws [`Menu`] and sends [`MenuRequest`]s. Leaving an edited map waits
//! in [`Menu::pending`] until the edits are saved or discarded.

use bevy::prelude::*;
use bevy::window::WindowCloseRequested;

use crate::config::{KeysConfig, SimulationConfig, UiConfig};
use crate::input::KeyboardCaptured;
use crate::maps::MapSource;
use crate::maps_plugin::MapRequest;
use crate::simulation::{MapChanged, Sim, SimCommand};

/// What fills the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// Home screen, with the colony living behind it.
    Home,
    /// The simulation and its HUD.
    Playing,
    /// Pause menu; the simulation is frozen.
    Paused,
}

/// Page of the home screen or of the pause menu.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    /// Buttons.
    #[default]
    Root,
    /// Map selection.
    Maps,
    /// Published experiments to replay.
    Experiments,
    /// Palettes, background and glow.
    Look,
    /// Mouse and keyboard controls.
    Controls,
}

/// An action that drops the current map, edits included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Leave {
    /// Back to the home screen.
    MainMenu,
    /// Play another map.
    Load(MapSource),
    /// Replay the experiment of this name.
    Replay(String),
    /// Play an empty map.
    NewEmpty,
    /// Close the application.
    Quit,
}

/// A request from the menus.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub enum MenuRequest {
    /// Start the current map from the home screen.
    Play,
    /// Open the pause menu.
    Open,
    /// Close the pause menu; the simulation is paused or not, as before.
    Resume,
    /// Close the pause menu and restart the map, keeping its edits.
    Restart,
    /// Show another page. From the simulation, going back from it returns there.
    Show(Page),
    /// Leave the map, after a confirmation when it has unsaved edits.
    Leave(Leave),
    /// Confirmation: leave and lose the edits.
    Discard,
    /// Confirmation: stay.
    Cancel,
}

/// State of the menus.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct Menu {
    /// Screen shown.
    pub screen: Screen,
    /// Page of the home screen or pause menu.
    pub page: Page,
    /// Action waiting for the edits to be saved or discarded.
    pub pending: Option<Leave>,
    /// A map was requested: play it as soon as it is there. A map that cannot
    /// be loaded thus leaves the menu open.
    loading: bool,
    /// Whether the simulation was paused when the pause menu opened.
    was_paused: bool,
    /// The page was opened from the simulation: going back returns there.
    direct: bool,
}

impl Menu {
    /// The first screen of the application.
    pub fn new(show_home: bool) -> Self {
        Self {
            screen: if show_home {
                Screen::Home
            } else {
                Screen::Playing
            },
            page: Page::Root,
            pending: None,
            loading: false,
            was_paused: false,
            direct: false,
        }
    }

    /// Whether a menu or a dialog covers the scene.
    pub fn is_open(&self) -> bool {
        self.screen != Screen::Playing || self.pending.is_some()
    }

    /// What the menu key does now.
    pub fn back(&self) -> Option<MenuRequest> {
        if self.pending.is_some() {
            return Some(MenuRequest::Cancel);
        }
        match (self.screen, self.page) {
            (Screen::Playing, _) => Some(MenuRequest::Open),
            (Screen::Paused, page) if self.direct && page != Page::Root => {
                Some(MenuRequest::Resume)
            }
            (_, Page::Maps | Page::Experiments | Page::Look | Page::Controls) => {
                Some(MenuRequest::Show(Page::Root))
            }
            (Screen::Paused, Page::Root) => Some(MenuRequest::Resume),
            (Screen::Home, Page::Root) => None,
        }
    }
}

/// Owns [`Menu`] and handles [`MenuRequest`]s.
///
/// Requires the `UiConfig`, `KeysConfig`, `SimulationConfig` and [`Sim`] resources.
pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        let show_home = app
            .world()
            .get_resource::<UiConfig>()
            .expect("MenuPlugin needs the UiConfig resource")
            .menu
            .show_home;
        app.insert_resource(Menu::new(show_home))
            .init_resource::<KeyboardCaptured>()
            .add_message::<MenuRequest>()
            .add_message::<MapRequest>()
            .add_message::<WindowCloseRequested>()
            .add_systems(Startup, wake_the_colony)
            .add_systems(Update, (menu_key, close_window, handle_requests).chain());
    }
}

/// What the menus send to the other plugins.
#[derive(bevy::ecs::system::SystemParam)]
struct Outbox<'w> {
    commands: MessageWriter<'w, SimCommand>,
    maps: MessageWriter<'w, MapRequest>,
    exit: MessageWriter<'w, AppExit>,
}

/// The colony lives behind the home screen even with `[simulation] start_paused`.
fn wake_the_colony(menu: Res<Menu>, mut commands: MessageWriter<SimCommand>) {
    if menu.screen == Screen::Home {
        commands.write(SimCommand::SetPaused(false));
    }
}

fn menu_key(
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeysConfig>,
    captured: Res<KeyboardCaptured>,
    menu: Res<Menu>,
    mut requests: MessageWriter<MenuRequest>,
) {
    // In the simulation, a text field of the drawer keeps the keys.
    if captured.0 && !menu.is_open() {
        return;
    }
    let reading_help = menu.is_open() && menu.page == Page::Controls;
    if keys.just_pressed(bindings.menu) || (keys.just_pressed(bindings.help) && reading_help) {
        if let Some(request) = menu.back() {
            requests.write(request);
        }
    } else if keys.just_pressed(bindings.help) && menu.pending.is_none() {
        requests.write(MenuRequest::Show(Page::Controls));
    }
}

/// The close button of the window quits like the menu does: not without a word when the
/// map has unsaved edits.
fn close_window(
    mut closed: MessageReader<WindowCloseRequested>,
    mut requests: MessageWriter<MenuRequest>,
) {
    if closed.read().count() > 0 {
        requests.write(MenuRequest::Leave(Leave::Quit));
    }
}

fn handle_requests(
    mut requests: MessageReader<MenuRequest>,
    mut changes: MessageReader<MapChanged>,
    mut menu: ResMut<Menu>,
    sim: Res<Sim>,
    time: Res<Time<Virtual>>,
    config: Res<SimulationConfig>,
    mut out: Outbox,
) {
    if changes.read().count() > 0 && menu.loading {
        menu.loading = false;
        // Another map chosen from the drawer keeps running or paused as it was.
        if menu.screen != Screen::Playing {
            play(&mut menu, &config, &mut out);
        }
    }
    for request in requests.read() {
        menu.loading = false;
        match request {
            MenuRequest::Play | MenuRequest::Restart => {
                let from_home = *request == MenuRequest::Play;
                out.commands.write(if from_home {
                    SimCommand::Start
                } else {
                    SimCommand::Reset
                });
                play(&mut menu, &config, &mut out);
            }
            MenuRequest::Open => pause(&mut menu, &time, &mut out),
            MenuRequest::Resume => {
                if menu.screen == Screen::Paused {
                    menu.screen = Screen::Playing;
                    out.commands.write(SimCommand::SetPaused(menu.was_paused));
                }
            }
            MenuRequest::Show(page) => {
                if menu.screen == Screen::Playing {
                    pause(&mut menu, &time, &mut out);
                    menu.direct = true;
                }
                menu.page = *page;
            }
            MenuRequest::Leave(action) => {
                if sim.has_unsaved_edits() {
                    menu.pending = Some(action.clone());
                } else {
                    leave(&mut menu, action.clone(), &mut out);
                }
            }
            MenuRequest::Discard => {
                if let Some(action) = menu.pending.take() {
                    // The other actions replace the map or close the application.
                    if action == Leave::MainMenu {
                        out.commands.write(SimCommand::RevertMap);
                    }
                    leave(&mut menu, action, &mut out);
                }
            }
            MenuRequest::Cancel => menu.pending = None,
        }
    }
    // "Save" in the confirmation: go on once the file is written. When saving
    // fails, the edits stay unsaved and the dialog stays open.
    if menu.pending.is_some() && !sim.has_unsaved_edits() {
        if let Some(action) = menu.pending.take() {
            leave(&mut menu, action, &mut out);
        }
    }
}

/// Opens the pause menu over the simulation; does nothing in a menu.
fn pause(menu: &mut Menu, time: &Time<Virtual>, out: &mut Outbox) {
    if menu.screen == Screen::Playing {
        menu.was_paused = time.is_paused();
        menu.screen = Screen::Paused;
        menu.page = Page::Root;
        menu.direct = false;
        out.commands.write(SimCommand::SetPaused(true));
    }
}

/// Shows the simulation, running unless `[simulation] start_paused`.
fn play(menu: &mut Menu, config: &SimulationConfig, out: &mut Outbox) {
    menu.screen = Screen::Playing;
    menu.page = Page::Root;
    out.commands
        .write(SimCommand::SetPaused(config.start_paused));
}

fn leave(menu: &mut Menu, action: Leave, out: &mut Outbox) {
    match action {
        Leave::MainMenu => {
            menu.screen = Screen::Home;
            menu.page = Page::Root;
            out.commands.write(SimCommand::SetPaused(false));
        }
        Leave::Load(source) => {
            menu.loading = true;
            out.maps.write(MapRequest::Load(source));
        }
        Leave::Replay(name) => {
            menu.loading = true;
            out.maps.write(MapRequest::Replay(name));
        }
        Leave::NewEmpty => {
            menu.loading = true;
            out.maps.write(MapRequest::NewEmpty);
        }
        Leave::Quit => {
            out.exit.write(AppExit::Success);
        }
    }
}
