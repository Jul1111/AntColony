//! Control panel built with egui.
//!
//! The UI never mutates the colony: it reads [`Simulation`] and sends
//! [`SimCommand`]s, editing a local [`Draft`] in between.

mod draft;
mod panel;
mod style;

pub use draft::{Draft, Edit};

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};

use crate::config::{LayoutPresets, PanelSide, Theme, UiConfig, VariantPresets};
use crate::input::KeyboardCaptured;
use crate::simulation::{SimCommand, SimEvent, SimPhase, SimSet, Simulation};
use panel::PanelContext;

/// Side panel with controls, stats, parameters and convergence chart.
pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(EguiPlugin::default())
            .add_systems(Startup, init_draft)
            .add_systems(Update, sync_draft.after(SimSet::Advance))
            .add_systems(EguiPrimaryContextPass, (apply_style, draw_panel).chain());
    }
}

fn init_draft(mut commands: Commands, simulation: Res<Simulation>) {
    commands.insert_resource(Draft {
        layout: simulation.layout().clone(),
        params: simulation.colony().params().clone(),
        speed: simulation.speed(),
        error: None,
    });
}

/// Rolls the draft back to the live values when the simulation rejects it.
fn sync_draft(
    mut events: MessageReader<SimEvent>,
    simulation: Res<Simulation>,
    mut draft: ResMut<Draft>,
) {
    for event in events.read() {
        if let SimEvent::CommandRejected(reason) = event {
            draft.layout = simulation.layout().clone();
            draft.params = simulation.colony().params().clone();
            draft.speed = simulation.speed();
            draft.error = Some(reason.clone());
        }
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

#[allow(clippy::too_many_arguments)] // one resource per concern, as Bevy systems do
fn draw_panel(
    mut contexts: EguiContexts,
    simulation: Res<Simulation>,
    phase: Res<State<SimPhase>>,
    config: Res<UiConfig>,
    theme: Res<Theme>,
    mut draft: ResMut<Draft>,
    mut presets: ResMut<VariantPresets>,
    mut layouts: ResMut<LayoutPresets>,
    mut captured: ResMut<KeyboardCaptured>,
    mut writer: MessageWriter<SimCommand>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let view = PanelContext {
        simulation: &simulation,
        phase: *phase.get(),
        ui: &config,
        theme: &theme,
    };
    // egui panels are laid out inside a root `Ui` covering the whole viewport.
    let mut root = egui::Ui::new(
        ctx.clone(),
        "aco_viewport".into(),
        egui::UiBuilder::new()
            .layer_id(egui::LayerId::background())
            .max_rect(ctx.viewport_rect()),
    );
    let side_panel = match config.panel_side {
        PanelSide::Left => egui::Panel::left("aco_panel"),
        PanelSide::Right => egui::Panel::right("aco_panel"),
    };
    let mut commands = Vec::new();
    side_panel
        .exact_size(config.panel_width)
        .resizable(false)
        .show(&mut root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                section(ui, "Controls", |ui| {
                    commands.extend(panel::controls(ui, &view, &mut draft));
                });
                section(ui, "Cities", |ui| {
                    commands.extend(panel::cities(ui, &config.ranges, &mut draft, &mut layouts));
                });
                section(ui, "Stats", |ui| panel::stats(ui, &view, &draft));
                section(ui, "Parameters", |ui| {
                    if panel::parameters(ui, &config.ranges, &mut draft, &mut presets)
                        == Edit::Commit
                    {
                        draft.error = None;
                        commands.push(SimCommand::SetParams(draft.params.clone()));
                    }
                });
                section(ui, "Convergence", |ui| panel::convergence(ui, &view));
            });
        });
    captured.set_if_neq(KeyboardCaptured(ctx.egui_wants_keyboard_input()));
    for command in commands {
        writer.write(command);
    }
    Ok(())
}

fn section(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    egui::CollapsingHeader::new(title)
        .default_open(true)
        .show(ui, body);
}
