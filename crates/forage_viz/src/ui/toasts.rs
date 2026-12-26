//! Notifications shown for a few seconds in the bottom-left corner.

use bevy::prelude::*;
use bevy_egui::egui;
use egui_phosphor::regular as icons;

use super::style::{panel_frame, to_egui};
use super::HudData;
use crate::config::UiConfig;
use crate::notify::{Level, Notification};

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
) {
    toasts.advance(time.delta_secs_f64());
    for notification in notifications.read() {
        toasts.push(notification.clone(), config.toast_duration);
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

/// Draws the toasts, the latest one ending at `bottom`.
pub(super) fn show(ctx: &egui::Context, bottom: f32, data: &HudData) {
    let margin = data.config.hud_margin;
    egui::Area::new("toasts".into())
        .pivot(egui::Align2::LEFT_BOTTOM)
        .fixed_pos(egui::pos2(margin, bottom))
        .interactable(false)
        // Above the menus and their veil.
        .order(egui::Order::Tooltip)
        .show(ctx, |ui| {
            for toast in data.toasts.iter() {
                let fade = toast.remaining as f32 / data.config.animation_time;
                let (glyph, color) = match toast.notification.level {
                    Level::Info => (icons::CHECK_CIRCLE, ui.visuals().selection.stroke.color),
                    Level::Error => (icons::WARNING_CIRCLE, to_egui(data.theme.error.0)),
                };
                ui.scope(|ui| {
                    ui.multiply_opacity(fade.clamp(0.0, 1.0));
                    panel_frame(ctx, &data.config.style).show(ui, |ui| {
                        // Long errors wrap instead of covering the tool bar.
                        ui.set_max_width(data.config.drawer_width);
                        ui.horizontal_top(|ui| {
                            ui.label(egui::RichText::new(glyph).color(color));
                            ui.add(egui::Label::new(&toast.notification.text).wrap());
                        });
                    });
                });
            }
        });
}
