//! Texts for lengths and times.

use forage_viz::units::{clock, length, scale_length, size};

#[test]
fn lengths_use_the_unit_that_reads_best() {
    assert_eq!(length(5.0), "5 mm");
    assert_eq!(length(50.0), "5 cm");
    assert_eq!(length(25.0), "2.5 cm");
    assert_eq!(length(2000.0), "2 m");
    assert_eq!(size(800.0, 505.0), "80 × 50.5 cm");
}

#[test]
fn clock_shows_hours() {
    assert_eq!(clock(0.0), "0:00:00");
    assert_eq!(clock(2820.9), "0:47:00");
    assert_eq!(clock(3.0 * 3600.0 + 61.0), "3:01:01");
}

#[test]
fn scale_length_is_round_and_fits() {
    for (longest, expected) in [(120.0, 100.0), (99.0, 50.0), (49.0, 20.0), (3.0, 2.0)] {
        let found = scale_length(longest);
        assert!((found - expected).abs() < 1e-3, "{longest}: {found}");
    }
}

#[test]
fn hours_read_as_a_clock() {
    let hour = forage_viz::units::hour;
    assert_eq!(hour(0.0), "00:00");
    assert_eq!(hour(14.5), "14:30");
    assert_eq!(hour(24.0), "00:00");
}
