//! Control panel built with egui.
//!
//! The panel is themed from `[theme]` / `[ui.style]` and laid out on the side
//! given by `[ui]`. It reads the simulation and sends `SimCommand`s.

mod panel;
mod style;

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};

use crate::config::{DefaultParams, KeysConfig, PanelSide, Theme, UiConfig};
use crate::editor::{EditorState, PointerCaptured};
use crate::input::KeyboardCaptured;
use crate::maps_plugin::{MapCatalog, MapRequest, MapStatus};
use crate::scene::{ActivePalette, PheromoneLayers};
use crate::simulation::{Sim, SimCommand};
use crate::stats::StatsHistory;

/// Everything the panel reads.
#[derive(bevy::ecs::system::SystemParam)]
struct PanelData<'w> {
    config: Res<'w, UiConfig>,
    theme: Res<'w, Theme>,
    keys: Res<'w, KeysConfig>,
    defaults: Res<'w, DefaultParams>,
    sim: Res<'w, Sim>,
    history: Res<'w, StatsHistory>,
    time: Res<'w, Time<Virtual>>,
    catalog: Res<'w, MapCatalog>,
    status: Res<'w, MapStatus>,
}

/// Everything the panel changes or sends.
#[derive(bevy::ecs::system::SystemParam)]
struct PanelOutput<'w, 's> {
    layers: ResMut<'w, PheromoneLayers>,
    palette: ResMut<'w, ActivePalette>,
    editor: ResMut<'w, EditorState>,
    commands: MessageWriter<'w, SimCommand>,
    requests: MessageWriter<'w, MapRequest>,
    keyboard: ResMut<'w, KeyboardCaptured>,
    pointer: ResMut<'w, PointerCaptured>,
    save_name: Local<'s, String>,
}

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

fn draw_panel(mut contexts: EguiContexts, data: PanelData, mut out: PanelOutput) -> Result {
    let config = &data.config;
    let PanelOutput {
        layers,
        palette,
        editor,
        commands,
        requests,
        keyboard,
        pointer,
        save_name,
    } = &mut out;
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
            ui.label(egui::RichText::new(&data.sim.map().name).weak());
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.separator();
                panel::controls(ui, &data.time, &config.sliders, &data.keys, commands);
                panel::layers(ui, layers);
                ui.separator();
                panel::statistics(ui, &data.sim, &data.history);
                panel::charts(ui, &data.history, config, &palette.palette);
                ui.separator();
                egui::CollapsingHeader::new("Look")
                    .default_open(false)
                    .show(ui, |ui| {
                        panel::look(ui, &data.theme, palette);
                    });
                ui.separator();
                egui::CollapsingHeader::new("Map")
                    .default_open(true)
                    .show(ui, |ui| {
                        panel::maps(
                            ui,
                            &data.catalog,
                            &data.status,
                            save_name,
                            &data.sim.map().name,
                            &data.theme,
                            requests,
                        );
                    });
                ui.separator();
                egui::CollapsingHeader::new("Edit")
                    .default_open(true)
                    .show(ui, |ui| {
                        panel::editor(ui, editor, &config.sliders, commands);
                    });
                ui.separator();
                egui::CollapsingHeader::new("Parameters")
                    .default_open(true)
                    .show(ui, |ui| {
                        panel::parameters(
                            ui,
                            &data.sim,
                            &data.defaults.0,
                            &config.sliders,
                            commands,
                        );
                    });
            });
        });
    keyboard.set_if_neq(KeyboardCaptured(ctx.egui_wants_keyboard_input()));
    pointer.set_if_neq(PointerCaptured(
        ctx.egui_wants_pointer_input() || ctx.is_pointer_over_egui(),
    ));
    Ok(())
}
