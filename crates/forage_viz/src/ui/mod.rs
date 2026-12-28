//! HUD drawn over the map with egui: a top bar, a tool bar, a drawer and toasts,
//! plus the home screen, the pause menu and the unsaved edits dialog.
//!
//! It reads the simulation and the settings, and sends messages (`SimCommand`,
//! `MapRequest`, `PaletteRequest`); it never changes the simulation directly.

mod ant_card;
mod blend;
mod controls;
mod drawer;
mod experiment_card;
mod experiments_page;
mod fields;
mod look;
mod maps_page;
mod menus;
mod parameters;
mod scale_bar;
mod senses;
mod story;
mod style;
mod toasts;
mod tool_bar;
mod top_bar;

pub use parameters::{changed_in, Setting, GROUPS, SETTINGS};
pub use senses::Senses;
pub use story::story;
pub use toasts::{Toast, Toasts};

use bevy::prelude::*;
use bevy_egui::{
    egui, EguiContexts, EguiGlobalSettings, EguiPlugin, EguiPostUpdateSet, EguiPrimaryContextPass,
    PrimaryEguiContext,
};

use crate::capture::{CaptureRequest, Capturing};
use crate::config::{DefaultParams, FollowConfig, KeysConfig, Palette, Theme, UiConfig};
use crate::editor::{EditorState, PointerCaptured};
use crate::experiments::{CurrentReplay, Experiments};
use crate::follow::Followed;
use crate::input::KeyboardCaptured;
use crate::maps_plugin::{MapCatalog, MapRequest};
use crate::menu::{Menu, MenuRequest, Page, Screen};
use crate::notify::Notification;
use crate::palettes_plugin::{PaletteLibrary, PaletteRequest};
use crate::scene::{ActivePalette, MainCamera};
use crate::settings::ResetSettings;
use crate::simulation::{PreviousRun, Sim, SimCommand};
use crate::stats::{ExportStats, StatsHistory};
use crate::traffic::GroundLayer;
use crate::view::CameraView;
use crate::window::FullScreen;

/// Page of the drawer.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum DrawerTab {
    /// Counters and charts.
    #[default]
    Stats,
    /// Run, speed and behaviour parameters.
    Parameters,
    /// Map list, saving, reverting.
    Map,
    /// Palettes, background, glow and trails.
    Look,
}

/// What the HUD remembers between frames.
#[derive(Resource, Debug, Default, Clone, PartialEq, Eq)]
pub struct HudState {
    /// Whether the drawer is open.
    pub drawer_open: bool,
    /// Page shown in the drawer.
    pub tab: DrawerTab,
    /// Whether a line tells what the colony is doing.
    pub story: bool,
    /// Whether the card of an experiment shows the publication; `None` until the user
    /// chooses: it then depends on the room.
    pub experiment_details: Option<bool>,
    /// Name typed for "Save as".
    pub map_name: String,
    /// Name typed in the palette editor.
    pub palette_name: String,
}

/// Everything the HUD reads.
#[derive(bevy::ecs::system::SystemParam)]
struct HudData<'w> {
    config: Res<'w, UiConfig>,
    theme: Res<'w, Theme>,
    keys: Res<'w, KeysConfig>,
    pressed: Res<'w, ButtonInput<KeyCode>>,
    defaults: Res<'w, DefaultParams>,
    sim: Res<'w, Sim>,
    history: Res<'w, StatsHistory>,
    time: Res<'w, Time<Virtual>>,
    catalog: Res<'w, MapCatalog>,
    library: Res<'w, PaletteLibrary>,
    toasts: Res<'w, Toasts>,
    previous: Res<'w, PreviousRun>,
    menu: Res<'w, Menu>,
    capturing: Res<'w, Capturing>,
    follow: Res<'w, FollowConfig>,
    experiments: Res<'w, Experiments>,
    replay: Res<'w, CurrentReplay>,
}

/// Everything the HUD changes or sends.
#[derive(bevy::ecs::system::SystemParam)]
struct HudOutput<'w> {
    hud: ResMut<'w, HudState>,
    layer: ResMut<'w, GroundLayer>,
    view: ResMut<'w, CameraView>,
    palette: ResMut<'w, ActivePalette>,
    editor: ResMut<'w, EditorState>,
    followed: ResMut<'w, Followed>,
    keyboard: ResMut<'w, KeyboardCaptured>,
    pointer: ResMut<'w, PointerCaptured>,
    commands: MessageWriter<'w, SimCommand>,
    previews: ResMut<'w, maps_page::Previews>,
    menu: MessageWriter<'w, MenuRequest>,
    fullscreen: ResMut<'w, FullScreen>,
    reset_settings: MessageWriter<'w, ResetSettings>,
    maps: MessageWriter<'w, MapRequest>,
    palettes: MessageWriter<'w, PaletteRequest>,
    notifications: MessageWriter<'w, Notification>,
    export: MessageWriter<'w, ExportStats>,
    capture: MessageWriter<'w, CaptureRequest>,
}

/// Shows the interface through the main camera.
fn attach(camera: On<Add<MainCamera>>, mut commands: Commands) {
    commands.entity(camera.entity).insert(PrimaryEguiContext);
}

/// Draws the HUD and reports when it uses the mouse or the keyboard.
pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(EguiPlugin::default());
        // The interface belongs to the main camera, not to the first one found.
        app.world_mut()
            .resource_mut::<EguiGlobalSettings>()
            .auto_create_primary_context = false;
        let story = app.world().resource::<UiConfig>().story;
        app.add_observer(attach)
            .insert_resource(HudState { story, ..default() })
            .init_resource::<Toasts>()
            .init_resource::<maps_page::Previews>()
            .add_message::<Notification>()
            .add_message::<ExportStats>()
            .add_message::<CaptureRequest>()
            .init_resource::<Capturing>()
            .add_systems(Update, toasts::collect)
            .add_systems(
                PostUpdate,
                blend::correct.in_set(EguiPostUpdateSet::PostProcessOutput),
            )
            .add_systems(EguiPrimaryContextPass, (apply_style, draw_hud).chain());
    }
}

/// Installs the fonts once, and the colors whenever the palette's accent changes.
fn apply_style(
    mut contexts: EguiContexts,
    theme: Res<Theme>,
    palette: Res<ActivePalette>,
    config: Res<UiConfig>,
    mut applied: Local<Option<Palette>>,
) -> Result {
    if applied.as_ref() != Some(&palette.palette) {
        let ctx = contexts.ctx_mut()?;
        if applied.is_none() {
            style::install_fonts(ctx);
        }
        style::apply(ctx, &theme, &palette.palette, &config.style);
        *applied = Some(palette.palette.clone());
    }
    Ok(())
}

fn draw_hud(
    mut contexts: EguiContexts,
    data: HudData,
    mut out: HudOutput,
    camera: Query<&Projection, With<MainCamera>>,
) -> Result {
    let ctx = contexts.ctx_mut()?.clone();
    if !style::fonts_ready(&ctx) || data.capturing.0 {
        return Ok(());
    }
    // The drawer key must stay usable in text fields, where Tab moves the focus.
    let playing = data.menu.screen == Screen::Playing;
    let toggled = playing && !out.keyboard.0 && data.pressed.just_pressed(data.keys.drawer);
    if toggled {
        out.hud.drawer_open = !out.hud.drawer_open;
    }
    let margin = data.config.hud_margin;
    // The map moves beside the drawer, and stays there under the pause menu.
    // It is also beside the home menu, and beside the Look page of the menus.
    let home = data.menu.screen == Screen::Home;
    let look = !playing && data.menu.page == Page::Look;
    let covered = if look || (out.hud.drawer_open && !home) {
        data.config.drawer_width + margin
    } else if home {
        -data.config.menu.home_width
    } else {
        0.0
    };
    let mut toasts = egui::pos2(margin, ctx.viewport_rect().bottom() - margin);
    // Above the tool bar, which stays in mind while a menu hides it.
    let mut covered = Vec2::new(covered, if home { 0.0 } else { out.view.target_covered.y });
    if playing {
        let top = top_bar::show(&ctx, &data, &mut out);
        let card = ant_card::show(&ctx, top, &data, &mut out)
            .or_else(|| experiment_card::show(&ctx, top, &data, &mut out));
        story::show(&ctx, top, card, &data, &out);
        let tools = tool_bar::show(&ctx, &data, &mut out);
        covered.y = tools.height() + 2.0 * margin;
        drawer::show(&ctx, top, tools, &data, &mut out);
        toasts.y = toasts::bottom_beside(&data, tools).min(toasts.y);
        if let Ok(Projection::Orthographic(view)) = camera.single() {
            let top = scale_bar::show(&ctx, toasts.y, view.scale, &data);
            toasts.y = top - margin;
        }
        toasts.x = toasts::left_beside(&ctx, toasts, card, margin);
    }
    if out.view.target_covered != covered {
        out.view.target_covered = covered;
    }
    menus::show(&ctx, &data, &mut out);
    toasts::show(&ctx, toasts, &data, &mut out);

    // Only text fields keep the keyboard: a focused button would react to Space
    // or Tab along with the shortcuts.
    let editing = ctx.text_edit_focused() && !toggled;
    if !editing {
        ctx.memory_mut(|memory| {
            if let Some(id) = memory.focused() {
                memory.surrender_focus(id);
            }
        });
    }
    // Menus stop the shortcuts and the mouse on the scene.
    let in_menu = data.menu.is_open();
    out.keyboard
        .set_if_neq(KeyboardCaptured(editing || in_menu));
    let over_hud = ctx
        .pointer_latest_pos()
        .and_then(|position| ctx.layer_id_at(position))
        .is_some_and(|layer| layer.order != egui::Order::Background);
    // An open popup also takes the click that closes it.
    let captured =
        in_menu || over_hud || ctx.egui_is_using_pointer() || egui::Popup::is_any_open(&ctx);
    out.pointer.set_if_neq(PointerCaptured(captured));
    Ok(())
}
