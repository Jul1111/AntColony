//! Simulation parameters, loaded from the `[ants]`, `[pheromones]`, `[climate]`
//! and `[colony]` config
//! sections.

use serde::{Deserialize, Serialize};

use crate::error::{non_negative, positive, ForageError, ForageResult};

/// `[ants]`: colony size and ant behaviour. Angles are in degrees.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AntParams {
    /// Workers in the colony.
    pub count: usize,
    /// Share of the workers that forage, 0 to 1; the others never leave the nest.
    pub forager_share: f32,
    /// Scouting trips per hour of a forager waiting in the nest, without any
    /// recruitment.
    pub scout_rate: f32,
    /// Foragers that leave because of one ant back with rich food, while all of them
    /// wait in the nest; proportionally fewer when fewer wait.
    pub recruits: f32,
    /// Mean time before recruited foragers calm down, in seconds.
    pub recruitment_time: f32,
    /// Seconds spent drinking at a food source.
    pub drink_time: f32,
    /// Seconds spent in the nest giving the food to other workers.
    pub unload_time: f32,
    /// Loads that each worker of a full colony holds; 0 for a colony that never gets
    /// full.
    pub full_loads: f32,
    /// How full the colony is at the start, 0 (starved) to 1.
    pub start_fullness: f32,
    /// Trips that foragers still make when the colony is full, as a share of those they
    /// make when it is starved, 0 to 1.
    pub full_exits: f32,
    /// Most seconds that unloading takes as the colony gets full.
    pub longest_unload: f32,
    /// Mean time before food is digested, in days.
    pub digestion_days: f32,
    /// Walking speed, in millimetres per second.
    pub speed: f32,
    /// Turning when a strong trail is smelled on one side only, in degrees per
    /// second.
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
    /// Sugar content that half of the ants accept when they first taste it, in moles per
    /// litre, in a colony that usually eats `usual_sugar`; the others walk on without
    /// drinking. 0: they accept everything.
    pub accepted_half: f32,
    /// How sharply ants tell richer food from poorer food when they taste it.
    pub accepted_power: f32,
    /// Sugar content of the usual food of the colony, in moles per litre.
    pub usual_sugar: f32,
    /// Chance that an ant remembers the way to its food source after one visit, 0 to 1.
    pub recall_first: f32,
    /// Same after three visits or more.
    pub recall_third: f32,
    /// Distance between two remembered places, in millimetres.
    pub route_step: f32,
    /// How far an ant stopped by a wall on its way home recognises its route, in
    /// millimetres.
    pub route_sight: f32,
    /// Seconds without reaching the next remembered place before an ant gives up its
    /// route.
    pub route_patience: f32,
    /// Seconds lost by both ants when they meet head-on; 0 for no contact.
    pub contact_time: f32,
    /// Distance at which two ants touch, in millimetres.
    pub contact_distance: f32,
    /// Share of its usual marks that an ant lays after 10 contacts over 20 cm, 0 to 1.
    pub crowded_marks: f32,
    /// Chance that an ant which has just entered a narrow branch is pushed to another
    /// one when it meets an ant head-on, 0 to 1.
    pub push_chance: f32,
    /// Width of the branches from which ants have room to pass each other without
    /// pushing, in millimetres.
    pub push_width: f32,
    /// Room taken by an ant drinking at the edge of a food source, in millimetres;
    /// 0 for no limit.
    pub drinking_space: f32,
    /// How many places an ant tries at a food source before it leaves without drinking.
    pub place_tries: u32,
    /// Chance that an ant that found no place goes home, 0 to 1; the others look for
    /// another source.
    pub turned_home: f32,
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

    /// Number of foragers in the colony.
    pub fn foragers(&self) -> usize {
        self.foragers_among(self.count)
    }

    /// Those of `workers` that go out for food.
    pub(crate) fn foragers_among(&self, workers: usize) -> usize {
        (workers as f32 * self.forager_share).round() as usize
    }

    /// Sensor angle, in radians.
    pub fn sensor_angle(&self) -> f32 {
        self.sensor_angle_deg.to_radians()
    }

    /// Checks every value.
    pub fn validate(&self) -> ForageResult<()> {
        if !(0.0..=1.0).contains(&self.forager_share) {
            return Err(ForageError::param(
                "ants.forager_share",
                "must be in [0, 1]",
            ));
        }
        non_negative("ants.scout_rate", self.scout_rate)?;
        non_negative("ants.recruits", self.recruits)?;
        positive("ants.recruitment_time", self.recruitment_time)?;
        non_negative("ants.drink_time", self.drink_time)?;
        non_negative("ants.unload_time", self.unload_time)?;
        non_negative("ants.full_loads", self.full_loads)?;
        non_negative("ants.longest_unload", self.longest_unload)?;
        positive("ants.digestion_days", self.digestion_days)?;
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
        for (name, chance) in [
            ("ants.recall_first", self.recall_first),
            ("ants.recall_third", self.recall_third),
            ("ants.crowded_marks", self.crowded_marks),
            ("ants.push_chance", self.push_chance),
            ("ants.turned_home", self.turned_home),
            ("ants.start_fullness", self.start_fullness),
            ("ants.full_exits", self.full_exits),
        ] {
            if !(0.0..=1.0).contains(&chance) {
                return Err(ForageError::param(name, "must be in [0, 1]"));
            }
        }
        non_negative("ants.accepted_half", self.accepted_half)?;
        positive("ants.accepted_power", self.accepted_power)?;
        positive("ants.usual_sugar", self.usual_sugar)?;
        positive("ants.route_step", self.route_step)?;
        non_negative("ants.contact_time", self.contact_time)?;
        // Smaller ones would need a huge grid to find the ants that meet.
        if !(self.contact_distance.is_finite() && self.contact_distance >= 0.5) {
            return Err(ForageError::param(
                "ants.contact_distance",
                "must be at least 0.5",
            ));
        }
        non_negative("ants.push_width", self.push_width)?;
        non_negative("ants.drinking_space", self.drinking_space)?;
        if self.place_tries == 0 {
            return Err(ForageError::param("ants.place_tries", "must be at least 1"));
        }
        positive("ants.route_sight", self.route_sight)?;
        positive("ants.route_patience", self.route_patience)?;
        non_negative("ants.u_turn_rate", self.u_turn_rate)?;
        non_negative("ants.u_turn_time", self.u_turn_time)?;
        positive("ants.give_up_time", self.give_up_time)
    }

    /// Chance that an ant drinks food of this `sugar` content when it first tastes it, in a
    /// colony whose stores hold `stored` moles per litre on average (0 when it has none:
    /// a starved colony takes anything).
    pub fn acceptance(&self, sugar: f32, stored: f32) -> f32 {
        let half = self.accepted_half * stored / self.usual_sugar;
        1.0 / (1.0 + (half / sugar).powf(self.accepted_power))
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
    /// Trail level added to both sides when an ant compares them.
    pub choice_offset: f32,
    /// How sharply ants favour the stronger side: 1 in proportion, 2 with its square.
    pub choice_power: f32,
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
        positive("pheromones.choice_offset", self.choice_offset)?;
        positive("pheromones.choice_power", self.choice_power)?;
        positive("pheromones.lifetime", self.lifetime)?;
        non_negative("pheromones.diffusion", self.diffusion)
    }
}

/// `[climate]`: temperature, in °C, and time of day.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClimateParams {
    /// Temperature, or its mean over a day with `day_night`.
    pub temperature: f32,
    /// Temperature at which `[ants]` and `[pheromones]` are given.
    pub reference: f32,
    /// How many times faster ants walk and trails vanish when it is 10 °C warmer.
    pub quickening: f32,
    /// No ant leaves the nest at this temperature or below.
    pub coldest: f32,
    /// Most ants leave the nest from this temperature...
    pub best_from: f32,
    /// ... to this one.
    pub best_to: f32,
    /// No ant leaves the nest at this temperature or above.
    pub hottest: f32,
    /// Whether the temperature follows the time of day.
    pub day_night: bool,
    /// Most difference with the mean temperature over a day.
    pub swing: f32,
    /// Hottest hour of the day, 0 to 24.
    pub hottest_hour: f32,
    /// Hour of the day when a simulation starts, 0 to 24.
    pub start_hour: f32,
}

impl ClimateParams {
    /// Checks every value.
    pub fn validate(&self) -> ForageResult<()> {
        if !self.temperature.is_finite() {
            return Err(ForageError::param("climate.temperature", "must be finite"));
        }
        positive("climate.quickening", self.quickening)?;
        non_negative("climate.swing", self.swing)?;
        let bounds = [self.coldest, self.best_from, self.best_to, self.hottest];
        let ordered = self.coldest < self.best_from
            && self.best_from <= self.best_to
            && self.best_to < self.hottest;
        if !(bounds.iter().all(|b| b.is_finite()) && ordered) {
            return Err(ForageError::param(
                "climate.coldest",
                "coldest < best_from <= best_to < hottest is needed",
            ));
        }
        if !(self.reference > self.coldest && self.reference < self.hottest) {
            return Err(ForageError::param(
                "climate.reference",
                "must be between coldest and hottest",
            ));
        }
        for (name, value) in [
            ("climate.hottest_hour", self.hottest_hour),
            ("climate.start_hour", self.start_hour),
        ] {
            if !(0.0..=24.0).contains(&value) {
                return Err(ForageError::param(name, "must be in [0, 24]"));
            }
        }
        Ok(())
    }
}

/// `[colony]`: births and deaths of workers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ColonyParams {
    /// Mean life of a worker that stays in the nest, in days; 0: nobody dies.
    pub lifespan_days: f32,
    /// How many times more often ants die outside than in the nest.
    pub outside_risk: f32,
    /// Eggs laid per day when the colony is full, fewer when it is hungry; 0: no births.
    pub eggs_per_day: f32,
    /// Mean time from an egg to a worker, in days.
    pub brood_days: f32,
}

impl ColonyParams {
    fn validate(&self) -> ForageResult<()> {
        non_negative("colony.lifespan_days", self.lifespan_days)?;
        non_negative("colony.outside_risk", self.outside_risk)?;
        non_negative("colony.eggs_per_day", self.eggs_per_day)?;
        positive("colony.brood_days", self.brood_days)
    }
}

/// All behaviour parameters of a simulation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ForageParams {
    /// Ant behaviour.
    pub ants: AntParams,
    /// Pheromone behaviour.
    pub pheromones: PheromoneParams,
    /// Temperature and time of day.
    pub climate: ClimateParams,
    /// Births and deaths.
    pub colony: ColonyParams,
}

impl ForageParams {
    /// Checks every value.
    pub fn validate(&self) -> ForageResult<()> {
        self.ants.validate()?;
        self.pheromones.validate()?;
        self.climate.validate()?;
        self.colony.validate()
    }
}
