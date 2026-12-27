//! How full the colony is, and what it changes.
//!
//! It is kept in double precision: digestion takes days, and what one step of the
//! simulation removes would be lost in the rounding of an `f32`.

use crate::params::AntParams;

/// Seconds in a day.
const DAY: f64 = 86_400.0;

/// Whether the colony gets full at all.
fn is_on(params: &AntParams) -> bool {
    params.full_loads > 0.0
}

/// How full the colony is when a simulation starts, 0 to 1.
pub(crate) fn at_start(params: &AntParams) -> f64 {
    if is_on(params) {
        f64::from(params.start_fullness)
    } else {
        0.0
    }
}

/// What is left of `fullness` after `dt` seconds of digestion.
pub(crate) fn digest(fullness: f64, params: &AntParams, dt: f32) -> f64 {
    if is_on(params) {
        fullness * (-f64::from(dt) / (f64::from(params.digestion_days) * DAY)).exp()
    } else {
        0.0
    }
}

/// `fullness` after one more load.
pub(crate) fn feed(fullness: f64, params: &AntParams) -> f64 {
    if is_on(params) {
        let loads = f64::from(params.full_loads) * params.count.max(1) as f64;
        (fullness + 1.0 / loads).min(1.0)
    } else {
        0.0
    }
}

/// How eager foragers are to leave: 1 when the colony is starved, `full_exits` when
/// it is full.
pub fn eagerness(fullness: f32, params: &AntParams) -> f32 {
    1.0 - (1.0 - params.full_exits) * fullness
}

/// Seconds that an ant takes to give its food to the others: fewer and fewer of them
/// have room for it.
pub fn unload_time(fullness: f32, params: &AntParams) -> f32 {
    let usual = params.unload_time;
    let room = (1.0 - fullness).max(f32::EPSILON);
    (usual / room).min(params.longest_unload.max(usual))
}
