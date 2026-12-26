//! Short messages for the user. Any plugin sends them; the HUD shows them as toasts.

use bevy::prelude::*;

/// Whether a notification reports a success or a failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// Something was done.
    Info,
    /// Something failed.
    Error,
}

/// A message shown for a few seconds.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct Notification {
    /// Text to show.
    pub text: String,
    /// Success or failure.
    pub level: Level,
}

impl Notification {
    /// Reports something done.
    pub fn info(text: impl ToString) -> Self {
        Self {
            text: text.to_string(),
            level: Level::Info,
        }
    }

    /// Reports a failure.
    pub fn error(text: impl ToString) -> Self {
        Self {
            text: text.to_string(),
            level: Level::Error,
        }
    }
}
