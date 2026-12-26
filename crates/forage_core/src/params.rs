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
    /// Turning when the trail is smelled on one side only, in degrees per second.
    /// It is proportional to the relative difference between both sides.
    pub turn_rate_deg: f32,
    /// Turning toward the remembered nest, or away from it to follow a trail to
    /// the food, in degrees per second.
    pub compass_rate_deg: f32,
    /// Random turning: standard deviation of the heading after one second, in degrees.
    pub wander_deg: f32,
    /// Angle between the heading and each antenna, in degrees.
    pub sensor_angle_deg: f32,
    /// How far the ant smells trails and perceives the nest and food, in millimetres.
    pub sensor_distance: f32,
    /// Error on the remembered place of the nest after walking one metre, in
    /// millimetres (standard deviation); it grows with the square root of the distance.
    pub path_error: f32,
    /// Share of the trips on which an ant explores instead of following trails, 0 to 1.
    pub ignore_trail: f32,
    /// Seconds a searching ant wanders before heading home empty-handed.
    pub give_up_time: f32,
}

impl AntParams {
    /// Steering rate, in radians per second.
    pub fn turn_rate(&self) -> f32 {
        self.turn_rate_deg.to_radians()
    }

    /// Random turning, in radians per square root of a second.
    pub fn wander(&self) -> f32 {
        self.wander_deg.to_radians()
    }

    /// Turning rate of the compass, in radians per second.
    pub fn compass_rate(&self) -> f32 {
        self.compass_rate_deg.to_radians()
    }

    /// Sensor angle, in radians.
    pub fn sensor_angle(&self) -> f32 {
        self.sensor_angle_deg.to_radians()
    }

    /// Checks every value.
    pub fn validate(&self) -> ForageResult<()> {
        positive("ants.spawn_per_second", self.spawn_per_second)?;
        positive("ants.speed", self.speed)?;
        non_negative("ants.turn_rate_deg", self.turn_rate_deg)?;
        non_negative("ants.compass_rate_deg", self.compass_rate_deg)?;
        non_negative("ants.wander_deg", self.wander_deg)?;
        non_negative("ants.path_error", self.path_error)?;
        if !(0.0..=180.0).contains(&self.sensor_angle_deg) {
            return Err(ForageError::param(
                "ants.sensor_angle_deg",
                "must be in [0, 180]",
            ));
        }
        positive("ants.sensor_distance", self.sensor_distance)?;
        if !(0.0..=1.0).contains(&self.ignore_trail) {
            return Err(ForageError::param("ants.ignore_trail", "must be in [0, 1]"));
        }
        positive("ants.give_up_time", self.give_up_time)
    }
}

/// `[pheromones]`: laying, perception and fading of trails.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PheromoneParams {
    /// Trail level added to a cell by an ant with food walking across it.
    pub deposit: f32,
    /// Trail level below which ants hardly perceive it.
    pub threshold: f32,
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
        positive("pheromones.threshold", self.threshold)?;
        positive("pheromones.lifetime", self.lifetime)?;
        non_negative("pheromones.diffusion", self.diffusion)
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
