//! Card of the experiment being replayed: the published result, and this run beside it.

use bevy_egui::egui;

use super::style::{panel_frame, strong, to_egui};
use super::HudData;
use crate::experiments::{counted, sides, Replay};
use crate::scene::ActivePalette;
use crate::units;

/// Where a replay is, in a few words.
fn progress(replay: &Replay, data: &HudData) -> String {
    let minutes = |minutes: f32| units::clock(f64::from(minutes) * 60.0);
    let experiment = &replay.experiment;
    if replay.altered {
        "Changed by hand: no longer the experiment. Restart to count again.".into()
    } else if replay.is_over(&data.sim) {
        "Over. Another seed gives another run.".into()
    } else if !replay.is_counting(&data.sim) {
        let from = minutes(experiment.count_from);
        format!("Counting starts at {from}")
    } else {
        let (now, end) = (units::clock(data.sim.time()), minutes(experiment.minutes));
        format!("Counting: {now} of {end}")
    }
}

/// Draws the card under the bar that ends at `top`, if an experiment is replayed; returns
/// the area it covers.
pub fn show(
    ctx: &egui::Context,
    top: f32,
    data: &HudData,
    palette: &ActivePalette,
) -> Option<egui::Rect> {
    let replay = data.replay.0.as_ref()?;
    let experiment = &replay.experiment;
    let (config, margin) = (&data.config, data.config.hud_margin);
    let card = egui::Area::new("experiment_card".into())
        .fixed_pos(egui::pos2(margin, top + margin))
        .show(ctx, |ui| {
            panel_frame(ctx, &config.style).show(ui, |ui| {
                ui.set_width(config.experiment_width);
                ui.label(strong(&experiment.name, &config.style))
                    .on_hover_text(format!("Assumed: {}", experiment.assumptions));
                ui.small("With real ants");
                for check in &experiment.checks {
                    ui.label(&check.published);
                    ui.hyperlink_to("Read the article", &check.source)
                        .on_hover_text(&check.source);
                }
                ui.separator();
                ui.small("In this run");
                ui.label(counted(&experiment.count));
                let share = replay.result().first_share();
                let names = sides(&experiment.count);
                bar(ui, share, names, to_egui(palette.palette.accent.into()));
                ui.small(progress(replay, data));
            });
        });
    Some(card.response.rect)
}

/// The share of each side: `first` of the events in `color`, the rest in a faint one.
fn bar(ui: &mut egui::Ui, first: Option<f32>, names: [&str; 2], color: egui::Color32) {
    let percent = |share: Option<f32>| match share {
        Some(share) => format!("{:.0} %", 100.0 * share),
        None => "–".into(),
    };
    ui.horizontal(|ui| {
        ui.label(format!("{} {}", names[0], percent(first)));
        let right = egui::Layout::right_to_left(egui::Align::Center);
        ui.with_layout(right, |ui| {
            ui.label(format!("{} {}", percent(first.map(|f| 1.0 - f)), names[1]));
        });
    });
    let size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y / 2.0);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let faint = ui.visuals().widgets.noninteractive.bg_stroke.color;
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, faint);
    if let Some(first) = first {
        let filled = egui::vec2(rect.width() * first, rect.height());
        painter.rect_filled(egui::Rect::from_min_size(rect.min, filled), 0.0, color);
    }
}
