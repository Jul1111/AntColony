//! The four panel sections: controls, stats, parameters, convergence.

use aco_core::{DepositSource, InstanceConfig, LayoutKind, VariantConfig, VariantKind};
use bevy_egui::egui::{self, Slider, Ui};
use egui_plot::{Legend, Line, Plot, PlotPoints};

use super::draft::{Draft, Edit};
use super::style::to_egui;
use crate::config::{LayoutPresets, Theme, UiConfig, UiRanges, VariantPresets};
use crate::simulation::{SimCommand, SimPhase, Simulation};

/// Everything the panel reads.
pub struct PanelContext<'a> {
    /// The simulation (read only).
    pub simulation: &'a Simulation,
    /// Current phase.
    pub phase: SimPhase,
    /// Layout and slider bounds.
    pub ui: &'a UiConfig,
    /// Colors.
    pub theme: &'a Theme,
}

/// Draws the controls section; returns the commands to send.
pub fn controls(ui: &mut Ui, ctx: &PanelContext<'_>, draft: &mut Draft) -> Vec<SimCommand> {
    let mut commands = Vec::new();
    ui.horizontal_wrapped(|ui| {
        let (label, command) = match ctx.phase {
            SimPhase::Running => ("⏸ Pause", Some(SimCommand::Pause)),
            SimPhase::Paused => ("▶ Play", Some(SimCommand::Play)),
            SimPhase::Finished => ("✔ Finished", None),
        };
        if ui
            .add_enabled(command.is_some(), egui::Button::new(label))
            .clicked()
        {
            commands.extend(command);
        }
        let paused = ctx.phase == SimPhase::Paused;
        if ui
            .add_enabled(paused, egui::Button::new("⏭ Step"))
            .clicked()
        {
            commands.push(SimCommand::Step);
        }
        if ui.button("↺ Reset").clicked() {
            commands.push(SimCommand::Reset);
        }
    });
    let range = ctx.ui.ranges.steps_per_second;
    let response = ui.add(
        Slider::new(&mut draft.speed, range.range())
            .logarithmic(true)
            .text("steps / s"),
    );
    if Edit::from_response(&response) == Edit::Commit {
        commands.push(SimCommand::SetSpeed(draft.speed));
    }
    commands
}

/// Draws the cities section; returns the commands to send.
///
/// A committed edit switches the simulation to the edited layout (new cities,
/// colony restarted); "New cities" redraws cities with the current layout.
pub fn cities(
    ui: &mut Ui,
    ranges: &UiRanges,
    draft: &mut Draft,
    presets: &mut LayoutPresets,
) -> Vec<SimCommand> {
    let mut edit = Edit::None;
    let count_slider = |ui: &mut Ui, value: &mut usize, range, text: &str| {
        Edit::from_response(&ui.add(Slider::new(value, range).text(text)))
    };

    let current = draft.layout.kind();
    let mut selected = current;
    egui::ComboBox::from_label("layout")
        .selected_text(selected.label())
        .show_ui(ui, |ui| {
            for kind in LayoutKind::ALL {
                ui.selectable_value(&mut selected, kind, kind.label());
            }
        });
    if selected != current {
        presets.remember(&draft.layout);
        draft.layout = presets.get(selected);
        edit = Edit::Commit;
    }

    match &mut draft.layout {
        InstanceConfig::Uniform { count, .. } | InstanceConfig::Circle { count, .. } => {
            edit = edit.or(count_slider(ui, count, ranges.city_count.range(), "cities"));
        }
        InstanceConfig::Clusters {
            clusters,
            per_cluster,
            spread,
            ..
        } => {
            edit = edit.or(count_slider(
                ui,
                clusters,
                ranges.clusters.range(),
                "clusters",
            ));
            edit = edit.or(count_slider(
                ui,
                per_cluster,
                ranges.per_cluster.range(),
                "cities per cluster",
            ));
            let response = ui.add(Slider::new(spread, ranges.spread.range()).text("spread"));
            edit = edit.or(Edit::from_response(&response));
        }
    }

    let mut commands = Vec::new();
    if edit == Edit::Commit {
        presets.remember(&draft.layout);
        commands.push(SimCommand::SetLayout(draft.layout.clone()));
    }
    ui.horizontal(|ui| {
        ui.label(format!("{} cities", draft.layout.node_count()));
        if ui.button("✦ New cities").clicked() {
            commands.push(SimCommand::NewInstance);
        }
    });
    commands
}

/// Draws the stats section.
pub fn stats(ui: &mut Ui, ctx: &PanelContext<'_>, draft: &Draft) {
    let error_color = to_egui(ctx.theme.error.0);
    let colony = ctx.simulation.colony();
    let last = colony.history().last();
    let fmt = |value: Option<f64>| value.map_or_else(|| "—".to_owned(), |v| format!("{v:.2}"));
    egui::Grid::new("stats").num_columns(2).show(ui, |ui| {
        let rows = [
            ("Variant", colony.variant_name().to_owned()),
            ("State", format!("{:?}", ctx.phase)),
            ("Iteration", colony.iteration().to_string()),
            ("Best length", fmt(colony.best().map(|t| t.length()))),
            ("Last iteration", fmt(last.map(|s| s.iteration_best))),
            ("Mean", fmt(last.map(|s| s.mean))),
            ("Cities", colony.instance().len().to_string()),
            ("Seed", colony.seed().to_string()),
        ];
        for (name, value) in rows {
            ui.label(name);
            ui.monospace(value);
            ui.end_row();
        }
    });
    if let Some(error) = &draft.error {
        ui.colored_label(error_color, error);
    }
}

/// Draws the parameters section; returns `Commit` when the draft should be sent.
pub fn parameters(
    ui: &mut Ui,
    ranges: &UiRanges,
    draft: &mut Draft,
    presets: &mut VariantPresets,
) -> Edit {
    let p = &mut draft.params;
    let mut edit = Edit::None;
    let slider =
        |ui: &mut Ui, value: &mut f64, range: std::ops::RangeInclusive<f64>, text: &str| {
            let response = ui.add(Slider::new(value, range).text(text));
            Edit::from_response(&response)
        };

    let response = ui.add(Slider::new(&mut p.ant_count, ranges.ant_count.range()).text("ants"));
    edit = edit.or(Edit::from_response(&response));
    edit = edit.or(slider(
        ui,
        &mut p.alpha,
        ranges.alpha.range(),
        "α pheromone weight",
    ));
    edit = edit.or(slider(
        ui,
        &mut p.beta,
        ranges.beta.range(),
        "β visibility weight",
    ));
    edit = edit.or(slider(
        ui,
        &mut p.evaporation,
        ranges.evaporation.range(),
        "ρ evaporation",
    ));
    edit = edit.or(slider(
        ui,
        &mut p.deposit,
        ranges.deposit.range(),
        "Q deposit",
    ));

    ui.separator();
    let current = p.variant.kind();
    let mut selected = current;
    egui::ComboBox::from_label("variant")
        .selected_text(selected.label())
        .show_ui(ui, |ui| {
            for kind in VariantKind::ALL {
                ui.selectable_value(&mut selected, kind, kind.label());
            }
        });
    if selected != current {
        presets.remember(&p.variant);
        p.variant = presets.get(selected);
        edit = Edit::Commit;
    }

    match &mut p.variant {
        VariantConfig::Acs {
            q0,
            local_evaporation,
        } => {
            edit = edit.or(slider(ui, q0, ranges.q0.range(), "q₀ exploitation"));
            edit = edit.or(slider(
                ui,
                local_evaporation,
                ranges.local_evaporation.range(),
                "ξ local evaporation",
            ));
        }
        VariantConfig::MaxMin {
            tau_min,
            tau_max,
            deposit_source,
        } => {
            edit = edit.or(slider(ui, tau_min, ranges.tau_min.range(), "τ min"));
            edit = edit.or(slider(ui, tau_max, ranges.tau_max.range(), "τ max"));
            ui.horizontal(|ui| {
                ui.label("deposit from");
                for (source, label) in [
                    (DepositSource::IterationBest, "iteration best"),
                    (DepositSource::BestSoFar, "best so far"),
                ] {
                    if ui.radio_value(deposit_source, source, label).changed() {
                        edit = Edit::Commit;
                    }
                }
            });
        }
    }
    if edit == Edit::Commit {
        presets.remember(&p.variant);
    }
    edit
}

/// Draws the convergence chart: best-so-far and mean length per iteration.
pub fn convergence(ui: &mut Ui, ctx: &PanelContext<'_>) {
    let history = ctx.simulation.colony().history();
    let start = history.len().saturating_sub(ctx.ui.history_window);
    let window = &history[start..];
    let series = |value: fn(&aco_core::IterationStats) -> f64| -> PlotPoints {
        window
            .iter()
            .map(|s| [s.iteration as f64, value(s)])
            .collect()
    };
    Plot::new("convergence")
        .height(ctx.ui.chart_height)
        .legend(Legend::default())
        .allow_scroll(false)
        .show(ui, |plot| {
            plot.line(
                Line::new("best", series(|s| s.best_so_far)).color(to_egui(ctx.theme.best_tour.0)),
            );
            plot.line(Line::new("mean", series(|s| s.mean)).color(to_egui(ctx.theme.accent.0)));
        });
}
