//! Simulation parameters, loaded from the `[ants]` and `[pheromones]` config sections.

use serde::{Deserialize, Serialize};

use crate::error::{non_negative, positive, ForageError, ForageResult};

/// `[ants]`: colony size and ant behaviour. Angles are in degrees.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AntParams {
    /// Maximum number of ants.
    pub count: usize,
    /// Ants leaving the nest per second until `count` is reached.
    pub spawn_per_second: f32,
    /// Walking speed, in millimetres per second.
    pub speed: f32,
    /// Maximum steering toward the strongest sensor, in degrees per second.
    pub turn_rate_deg: f32,
    /// Maximum random steering, in degrees per second.
    pub wander_deg: f32,
    /// Angle between the front sensor and each side sensor, in degrees.
    pub sensor_angle_deg: f32,
    /// Distance from the ant to its sensors, in millimetres.
    pub sensor_distance: f32,
    /// Random spread on each side of a U-turn after hitting a wall, in degrees.
    pub bounce_spread_deg: f32,
    /// Seconds a searching ant wanders before heading home empty-handed.
    pub give_up_time: f32,
}

impl AntParams {
    /// Steering rate, in radians per second.
    pub fn turn_rate(&self) -> f32 {
        self.turn_rate_deg.to_radians()
    }

    /// Random steering rate, in radians per second.
    pub fn wander(&self) -> f32 {
        self.wander_deg.to_radians()
    }

    /// Sensor angle, in radians.
    pub fn sensor_angle(&self) -> f32 {
        self.sensor_angle_deg.to_radians()
    }

    /// Bounce spread, in radians.
    pub fn bounce_spread(&self) -> f32 {
        self.bounce_spread_deg.to_radians()
    }

    /// Checks every value.
    pub fn validate(&self) -> ForageResult<()> {
        positive("ants.spawn_per_second", self.spawn_per_second)?;
        positive("ants.speed", self.speed)?;
        non_negative("ants.turn_rate_deg", self.turn_rate_deg)?;
        non_negative("ants.wander_deg", self.wander_deg)?;
        if !(0.0..=180.0).contains(&self.sensor_angle_deg) {
            return Err(ForageError::param(
                "ants.sensor_angle_deg",
                "must be in [0, 180]",
            ));
        }
        positive("ants.sensor_distance", self.sensor_distance)?;
        if !(0.0..=180.0).contains(&self.bounce_spread_deg) {
            return Err(ForageError::param(
                "ants.bounce_spread_deg",
                "must be in [0, 180]",
            ));
        }
        positive("ants.give_up_time", self.give_up_time)
    }
}

/// `[pheromones]`: deposit, decay and spreading of the two fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PheromoneParams {
    /// Mark level laid right after leaving a source.
    pub deposit: f32,
    /// Mark decay: `deposit × e^(−t / decay_time)`, `t` in seconds since the last source.
    pub decay_time: f32,
    /// Mean lifetime of a trail, in seconds: without new marks, `e^(−1)` (37 %)
    /// of it is left after this time.
    pub lifetime: f32,
    /// Diffusion rate toward neighbouring cells, per second (0 disables it).
    pub diffusion: f32,
}

impl PheromoneParams {
    /// Checks every value.
    pub fn validate(&self) -> ForageResult<()> {
        non_negative("pheromones.deposit", self.deposit)?;
        positive("pheromones.decay_time", self.decay_time)?;
        positive("pheromones.lifetime", self.lifetime)?;
        non_negative("pheromones.diffusion", self.diffusion)
    }

    /// Mark level of an ant that left its last source `elapsed` seconds ago.
    pub fn deposit_after(&self, elapsed: f32) -> f32 {
        self.deposit * (-elapsed / self.decay_time).exp()
    }
}

/// All behaviour parameters of a simulation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ForageParams {
    /// Ant behaviour.
    pub ants: AntParams,
    /// Pheromone behaviour.
    pub pheromones: PheromoneParams,
}

impl ForageParams {
    /// Checks every value.
    pub fn validate(&self) -> ForageResult<()> {
        self.ants.validate()?;
        self.pheromones.validate()
    }
}
