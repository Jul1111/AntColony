//! Card of the experiment being replayed: the published result, and this run beside it.

use bevy_egui::egui;
use egui_phosphor::regular as icons;

use super::style::{panel_frame, strong, to_egui};
use super::{HudData, HudOutput};
use crate::experiments::{counted, sides, Replay};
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
/// the area it covers. Unless the user chose, the publication is folded when the drawer and
/// the window leave little room, so that the card does not cover the map.
pub fn show(
    ctx: &egui::Context,
    top: f32,
    data: &HudData,
    out: &mut HudOutput,
) -> Option<egui::Rect> {
    let replay = data.replay.0.as_ref()?;
    let experiment = &replay.experiment;
    let (config, margin) = (&data.config, data.config.hud_margin);
    let room = ctx.viewport_rect().width() - out.view.target_covered.x;
    let details = out.hud.experiment_details;
    let details = details.unwrap_or(room >= config.experiment_room);
    let accent = to_egui(out.palette.palette.accent.into());
    let mut toggled = false;
    let card = egui::Area::new("experiment_card".into())
        .fixed_pos(egui::pos2(margin, top + margin))
        .show(ctx, |ui| {
            panel_frame(ctx, &config.style).show(ui, |ui| {
                ui.set_width(config.experiment_width);
                let (glyph, hint) = if details {
                    (icons::CARET_UP, "Hide the published result")
                } else {
                    (icons::CARET_DOWN, "Show the published result")
                };
                // The button first, at the right: a long name wraps beside it.
                let right = egui::Layout::right_to_left(egui::Align::Min);
                ui.with_layout(right, |ui| {
                    let button = egui::Button::selectable(false, glyph);
                    toggled = ui.add(button).on_hover_text(hint).clicked();
                    ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                        ui.label(strong(&experiment.name, &config.style))
                            .on_hover_text(format!("Assumed: {}", experiment.assumptions));
                    });
                });
                if details {
                    ui.small("With real ants");
                    for check in &experiment.checks {
                        ui.label(&check.published);
                        ui.hyperlink_to("Read the article", &check.source)
                            .on_hover_text(&check.source);
                    }
                    ui.separator();
                    ui.small("In this run");
                }
                ui.label(counted(&experiment.count));
                let share = replay.result().first_share();
                let names = sides(&experiment.count);
                bar(ui, share, names, accent);
                ui.small(progress(replay, data));
            });
        });
    if toggled {
        out.hud.experiment_details = Some(!details);
    }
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
