//! Notifications shown for a few seconds in the bottom-left corner.

use bevy::prelude::*;
use bevy_egui::egui;
use egui_phosphor::regular as icons;

use super::style::panel_frame;
use super::{HudData, HudOutput};
use crate::config::UiConfig;
use crate::notify::{Action, Level, Notification};
use crate::simulation::{PreviousRun, SimCommand};

/// Name of the area that holds the toasts.
const AREA: &str = "toasts";

/// A notification on screen.
#[derive(Debug, Clone, PartialEq)]
pub struct Toast {
    /// What it says.
    pub notification: Notification,
    /// Seconds left on screen.
    pub remaining: f64,
}

/// Notifications on screen, oldest first.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct Toasts {
    items: Vec<Toast>,
}

impl Toasts {
    /// Shows `notification` for `duration` seconds. One already on screen is
    /// kept longer instead of being shown twice (e.g. an error repeated by a drag).
    pub fn push(&mut self, notification: Notification, duration: f64) {
        self.items.retain(|t| t.notification != notification);
        self.items.push(Toast {
            notification,
            remaining: duration,
        });
    }

    /// Lets `seconds` go by and drops the expired toasts.
    pub fn advance(&mut self, seconds: f64) {
        for toast in &mut self.items {
            toast.remaining -= seconds;
        }
        self.items.retain(|t| t.remaining > 0.0);
    }

    /// Toasts on screen, oldest first.
    pub fn iter(&self) -> impl Iterator<Item = &Toast> {
        self.items.iter()
    }
}

/// Ages the toasts, on real time so they also expire while paused, and adds new ones.
pub(super) fn collect(
    time: Res<Time<Real>>,
    config: Res<UiConfig>,
    mut notifications: MessageReader<Notification>,
    mut toasts: ResMut<Toasts>,
    mut previous: ResMut<PreviousRun>,
) {
    toasts.advance(time.delta_secs_f64());
    for notification in notifications.read() {
        let duration = match notification.action {
            Some(_) => config.action_duration,
            None => config.toast_duration,
        };
        toasts.push(notification.clone(), duration);
    }
    let offered = toasts.iter().any(|t| t.notification.action.is_some());
    if previous.0.is_some() && !offered {
        previous.0 = None;
    }
}

/// Where toasts must end to leave the tool bar visible: above it when the window
/// is too narrow for both side by side.
pub(super) fn bottom_beside(data: &HudData, tools: egui::Rect) -> f32 {
    let margin = data.config.hud_margin;
    let padding = 2.0 * data.config.style.item_spacing;
    if margin + data.config.drawer_width + padding + margin > tools.left() {
        tools.top() - margin
    } else {
        f32::INFINITY
    }
}

/// Where toasts must start to leave the `card` of the followed ant readable: beside it when
/// those of the last frame, moved to end at `corner`, would cover it.
pub(super) fn left_beside(
    ctx: &egui::Context,
    corner: egui::Pos2,
    card: Option<egui::Rect>,
    margin: f32,
) -> f32 {
    let height = ctx
        .memory(|memory| memory.area_rect(AREA))
        .map_or(0.0, |area| area.height());
    match card {
        Some(card) if corner.y - height < card.bottom() => card.right() + margin,
        _ => corner.x,
    }
}

/// Draws the toasts, the latest one with its lower left corner at `corner`.
pub(super) fn show(ctx: &egui::Context, corner: egui::Pos2, data: &HudData, out: &mut HudOutput) {
    // A run cannot go on any more once the map has changed.
    let can_resume = data.previous.0.is_some();
    let shown = |toast: &&Toast| toast.notification.action.is_none() || can_resume;
    let clickable = data
        .toasts
        .iter()
        .filter(shown)
        .any(|t| t.notification.action.is_some());
    egui::Area::new(AREA.into())
        .pivot(egui::Align2::LEFT_BOTTOM)
        .fixed_pos(corner)
        .interactable(clickable)
        // Above the menus and their veil.
        .order(egui::Order::Tooltip)
        .show(ctx, |ui| {
            for toast in data.toasts.iter().filter(shown) {
                let fade = toast.remaining as f32 / data.config.animation_time;
                let (glyph, color) = match toast.notification.level {
                    // Not the accent: it is red in some palettes, like the errors.
                    Level::Info => (icons::CHECK_CIRCLE, ui.visuals().text_color()),
                    Level::Error => (icons::WARNING_CIRCLE, ui.visuals().error_fg_color),
                };
                ui.scope(|ui| {
                    ui.multiply_opacity(fade.clamp(0.0, 1.0));
                    panel_frame(ctx, &data.config.style).show(ui, |ui| {
                        // Long errors wrap instead of covering the tool bar.
                        ui.set_max_width(data.config.drawer_width);
                        ui.horizontal_top(|ui| {
                            ui.label(egui::RichText::new(glyph).color(color));
                            ui.add(egui::Label::new(&toast.notification.text).wrap());
                            if toast.notification.action == Some(Action::ResumeRun)
                                && ui
                                    .button("Undo")
                                    .on_hover_text("Go on with the run before the restart")
                                    .clicked()
                            {
                                out.commands.write(SimCommand::ResumeRun);
                            }
                        });
                    });
                });
            }
        });
}
