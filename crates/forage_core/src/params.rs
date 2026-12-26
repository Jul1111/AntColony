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
    /// U-turns per second of an ant on a faint trail that leads the wrong way.
    pub u_turn_rate: f32,
    /// Seconds during which an ant keeps to its new way after a U-turn.
    pub u_turn_time: f32,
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
        non_negative("ants.u_turn_rate", self.u_turn_rate)?;
        non_negative("ants.u_turn_time", self.u_turn_time)?;
        positive("ants.give_up_time", self.give_up_time)
    }
}

/// `[pheromones]`: laying, perception and fading of trails.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PheromoneParams {
    /// Trail level added to a cell by an ant leaving a rich and far food source, the
    /// most an ant lays; the parameters below lower it.
    pub deposit: f32,
    /// How much more ants lay for rich food than for poor food (0.43: 43 % more).
    pub sugar_effect: f32,
    /// Sugar content of poor food, in moles per litre.
    pub poor_sugar: f32,
    /// Sugar content of rich food, in moles per litre.
    pub rich_sugar: f32,
    /// How many times more an ant lays at the start of its trip than at its end.
    pub start_ratio: f32,
    /// How many times more it lays for food `far` from the nest than `near` it.
    pub far_ratio: f32,
    /// Distance of near food, in millimetres.
    pub near: f32,
    /// Distance of far food, in millimetres.
    pub far: f32,
    /// What ants going back to known food lay, relative to ants bringing some home.
    pub outbound: f32,
    /// Share of the trips on which an ant lays nothing.
    pub silent_share: f32,
    /// Trail level at which ants lay, and turn back, half as much as on a new trail.
    pub crowding: f32,
    /// Trail level below which ants hardly perceive it.
    pub threshold: f32,
    /// Mean lifetime of a trail, in seconds: without new marks, `e^(−1)` (37 %)
    /// of it is left after this time.
    pub lifetime: f32,
    /// Diffusion rate toward neighbouring cells, per second (0 disables it).
    pub diffusion: f32,
}

impl PheromoneParams {
    /// How rich food is, from 0 (`poor_sugar` or less) to 1 (`rich_sugar` or more).
    /// It follows the logarithm of the `sugar` content.
    pub fn richness(&self, sugar: f32) -> f32 {
        let scale = (self.rich_sugar / self.poor_sugar).ln();
        ((sugar / self.poor_sugar).ln() / scale).clamp(0.0, 1.0)
    }

    /// Effect of the `sugar` content of the food on trail laying, 1 for rich food.
    pub fn sugar_factor(&self, sugar: f32) -> f32 {
        (1.0 + self.sugar_effect * self.richness(sugar)) / (1.0 + self.sugar_effect)
    }

    /// Effect of the `distance` between the food and the nest, 1 for `far` and more.
    pub fn distance_factor(&self, distance: f32) -> f32 {
        let power = self.far_ratio.ln() / (self.far / self.near).ln();
        (distance.clamp(self.near, self.far) / self.far).powf(power)
    }

    /// Checks every value.
    pub fn validate(&self) -> ForageResult<()> {
        non_negative("pheromones.deposit", self.deposit)?;
        non_negative("pheromones.sugar_effect", self.sugar_effect)?;
        positive("pheromones.poor_sugar", self.poor_sugar)?;
        positive("pheromones.near", self.near)?;
        positive("pheromones.crowding", self.crowding)?;
        non_negative("pheromones.outbound", self.outbound)?;
        for (name, value, least) in [
            ("pheromones.start_ratio", self.start_ratio, 1.0),
            ("pheromones.far_ratio", self.far_ratio, 1.0),
        ] {
            if !(value.is_finite() && value >= least) {
                return Err(ForageError::param(name, "must be at least 1"));
            }
        }
        if !(self.rich_sugar.is_finite() && self.rich_sugar > self.poor_sugar) {
            return Err(ForageError::param(
                "pheromones.rich_sugar",
                "must be greater than poor_sugar",
            ));
        }
        if !(self.far.is_finite() && self.far > self.near) {
            return Err(ForageError::param(
                "pheromones.far",
                "must be greater than near",
            ));
        }
        if !(0.0..=1.0).contains(&self.silent_share) {
            return Err(ForageError::param(
                "pheromones.silent_share",
                "must be in [0, 1]",
            ));
        }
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
