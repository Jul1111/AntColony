//! Values being edited in the panel, before they reach the simulation.

use aco_core::{ColonyParams, InstanceConfig};
use bevy::prelude::*;

/// Editable copy of the city layout, colony parameters and speed.
///
/// Sliders edit this copy every frame; it is sent to the simulation as a
/// [`SimCommand`](crate::simulation::SimCommand) only when an edit is committed.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct Draft {
    /// City layout being edited.
    pub layout: InstanceConfig,
    /// Parameters being edited.
    pub params: ColonyParams,
    /// Speed being edited, in steps per second.
    pub speed: f64,
    /// Last error reported by the simulation, shown in the panel.
    pub error: Option<String>,
}

/// What a widget interaction means for the draft.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Edit {
    /// Nothing to send.
    #[default]
    None,
    /// The edit is final (slider released, value typed, option picked).
    Commit,
}

impl Edit {
    /// Classifies a widget response: dragging is a preview, releasing or a
    /// non-drag change (click, keyboard) commits.
    pub fn from_response(response: &bevy_egui::egui::Response) -> Self {
        if response.drag_stopped() || (response.changed() && !response.dragged()) {
            Self::Commit
        } else {
            Self::None
        }
    }

    /// Combines two edits: any commit wins.
    pub fn or(self, other: Self) -> Self {
        if self == Self::Commit || other == Self::Commit {
            Self::Commit
        } else {
            Self::None
        }
    }
}
