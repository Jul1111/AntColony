//! Time of day, temperature, and what they change.

use std::f32::consts::TAU;

use crate::params::{ClimateParams, ForageParams};

/// Hours in a day.
const DAY: f64 = 24.0;

/// Hour of the day (0 to 24) after `time` seconds of simulation.
pub fn hour(time: f64, climate: &ClimateParams) -> f32 {
    let hours = f64::from(climate.start_hour) + time / 3600.0;
    hours.rem_euclid(DAY) as f32
}

/// Temperature after `time` seconds of simulation, in °C.
pub fn temperature(time: f64, climate: &ClimateParams) -> f32 {
    if !climate.day_night {
        return climate.temperature;
    }
    let since_hottest = (hour(time, climate) - climate.hottest_hour) / DAY as f32;
    climate.temperature + climate.swing * (TAU * since_hottest).cos()
}

/// How much faster everything goes than at the `reference` temperature. It stops rising
/// at the temperature that ants do not stand.
pub fn quickening(temperature: f32, climate: &ClimateParams) -> f32 {
    let warmer = temperature.min(climate.hottest) - climate.reference;
    climate.quickening.powf(warmer / 10.0)
}

/// How many ants leave the nest, 1 at the `reference` temperature.
pub fn activity(temperature: f32, climate: &ClimateParams) -> f32 {
    let share = |t: f32| {
        let cold = (t - climate.coldest) / (climate.best_from - climate.coldest);
        let hot = (climate.hottest - t) / (climate.hottest - climate.best_to);
        cold.min(hot).clamp(0.0, 1.0)
    };
    share(temperature) / share(climate.reference)
}

/// `params` as they are at `temperature`: ants walk faster and trails vanish sooner when
/// it is warm.
pub fn adapt(params: &ForageParams, temperature: f32) -> ForageParams {
    let factor = quickening(temperature, &params.climate);
    let mut adapted = params.clone();
    adapted.ants.speed *= factor;
    adapted.pheromones.lifetime /= factor;
    adapted
}
