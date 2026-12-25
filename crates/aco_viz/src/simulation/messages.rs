//! Messages into and out of the simulation.

use aco_core::{ColonyParams, InstanceConfig, IterationStats};
use bevy::prelude::*;

/// Requests sent to the simulation (by the UI, keyboard shortcuts, ...).
#[derive(Debug, Clone, PartialEq, Message)]
pub enum SimCommand {
    /// Start or resume running.
    Play,
    /// Pause.
    Pause,
    /// Switch between running and paused.
    TogglePause,
    /// Advance a single step (only while paused).
    Step,
    /// Restart the colony on the same cities.
    Reset,
    /// Generate new cities and restart.
    NewInstance,
    /// Switch to another city layout, generate cities with it and restart.
    SetLayout(InstanceConfig),
    /// Apply new colony parameters; pheromones are kept.
    SetParams(ColonyParams),
    /// Change the speed, in steps per second.
    SetSpeed(f64),
}

/// Notifications emitted by the simulation.
#[derive(Debug, Clone, PartialEq, Message)]
pub enum SimEvent {
    /// An iteration completed.
    IterationCompleted(IterationStats),
    /// The colony restarted on the same cities.
    Reset,
    /// New cities were generated.
    InstanceChanged,
    /// A command was rejected (e.g. invalid parameters).
    CommandRejected(String),
}
