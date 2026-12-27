//! Texts for lengths and times. One world unit is one millimetre.

/// `millimetres` in the unit that reads best: `4 mm`, `2.5 cm`, `1 m`.
pub fn length(millimetres: f32) -> String {
    if millimetres < 10.0 {
        format!("{} mm", rounded(millimetres))
    } else if millimetres < 1000.0 {
        format!("{} cm", rounded(millimetres / 10.0))
    } else {
        format!("{} m", rounded(millimetres / 1000.0))
    }
}

/// Size of a map, in centimetres: `80 × 50 cm`.
pub fn size(width: f32, height: f32) -> String {
    format!("{} × {} cm", rounded(width / 10.0), rounded(height / 10.0))
}

/// Time of day, from hours since midnight: `14:30`.
pub fn hour(hours: f32) -> String {
    let minutes = (hours * 60.0) as u32 % (24 * 60);
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// `value` with at most one decimal.
fn rounded(value: f32) -> f32 {
    (value * 10.0).round() / 10.0
}

/// Simulated time as `h:mm:ss`.
pub fn clock(seconds: f64) -> String {
    let seconds = seconds.max(0.0) as u64;
    let (hours, minutes) = (seconds / 3600, seconds / 60 % 60);
    format!("{hours}:{minutes:02}:{:02}", seconds % 60)
}

/// Longest length of the form 1, 2 or 5 × 10ⁿ that is at most `longest`
/// (finite and above 0), for a scale bar.
pub fn scale_length(longest: f32) -> f32 {
    let power = 10f32.powf(longest.log10().floor());
    let step = [5.0, 2.0, 1.0]
        .into_iter()
        .find(|step| step * power <= longest)
        .unwrap_or(1.0);
    step * power
}
