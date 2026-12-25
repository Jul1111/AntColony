//! Control panel built with egui.
//!
//! The panel is themed from `[theme]` / `[ui.style]` and laid out on the side
//! given by `[ui]`. Simulation sections are added by the foraging plugins.

mod style;

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};

use crate::config::{PanelSide, Theme, UiConfig};
use crate::input::KeyboardCaptured;

/// Side panel shell.
pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(EguiPlugin::default())
            .add_systems(EguiPrimaryContextPass, (apply_style, draw_panel).chain());
    }
}

fn apply_style(
    mut contexts: EguiContexts,
    theme: Res<Theme>,
    config: Res<UiConfig>,
    mut applied: Local<bool>,
) -> Result {
    if !*applied {
        style::apply(contexts.ctx_mut()?, &theme, &config.style);
        *applied = true;
    }
    Ok(())
}

fn draw_panel(
    mut contexts: EguiContexts,
    config: Res<UiConfig>,
    mut captured: ResMut<KeyboardCaptured>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    // egui panels are laid out inside a root `Ui` covering the whole viewport.
    let mut root = egui::Ui::new(
        ctx.clone(),
        "viewport".into(),
        egui::UiBuilder::new()
            .layer_id(egui::LayerId::background())
            .max_rect(ctx.viewport_rect()),
    );
    let side_panel = match config.panel_side {
        PanelSide::Left => egui::Panel::left("side_panel"),
        PanelSide::Right => egui::Panel::right("side_panel"),
    };
    side_panel
        .exact_size(config.panel_width)
        .resizable(false)
        .show(&mut root, |ui| {
            ui.heading("AntColony");
            ui.label("Foraging simulation: work in progress.");
        });
    captured.set_if_neq(KeyboardCaptured(ctx.egui_wants_keyboard_input()));
    Ok(())
}
