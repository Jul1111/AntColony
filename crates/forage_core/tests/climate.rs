//! Effects of the temperature and of the time of day.

use forage_core::climate::{activity, adapt, hour, quickening, temperature};
use forage_core::{ForageParams, Map, Simulation};

/// The parameters of `config/default.toml`.
fn params() -> ForageParams {
    toml::from_str(include_str!("../../../config/default.toml")).unwrap()
}

/// Loads delivered in 40 minutes by a colony that never gets full.
fn delivered(change: impl Fn(&mut ForageParams)) -> u64 {
    let map: Map = toml::from_str(
        r#"
name = "Corridor"
width = 300.0
height = 80.0
nest = { position = [30.0, 40.0], radius = 15.0 }
food = [{ position = [270.0, 40.0], radius = 15.0, amount = 100000 }]
"#,
    )
    .unwrap();
    let mut p = params();
    p.ants.count = 500;
    p.ants.scout_rate = 30.0;
    p.ants.full_loads = 0.0;
    change(&mut p);
    let mut sim = Simulation::new(map, 4.0, p, Some(3)).unwrap();
    for _ in 0..(40 * 60 * 20) {
        sim.step(0.05);
    }
    sim.stats().delivered
}

#[test]
fn nothing_changes_at_the_reference_temperature() {
    let p = params();
    assert_eq!(p.climate.temperature, p.climate.reference);
    assert_eq!(adapt(&p, p.climate.reference), p);
    assert_eq!(activity(p.climate.reference, &p.climate), 1.0);
}

#[test]
fn ten_degrees_change_speed_and_trails() {
    let p = params();
    let warm = adapt(&p, p.climate.reference + 10.0);
    let factor = p.climate.quickening;
    assert!((warm.ants.speed / p.ants.speed - factor).abs() < 1e-3);
    assert!((p.pheromones.lifetime / warm.pheromones.lifetime - factor).abs() < 1e-3);
    // No faster than at the temperature that ants do not stand.
    let hottest = p.climate.hottest;
    assert_eq!(
        quickening(hottest + 20.0, &p.climate),
        quickening(hottest, &p.climate)
    );
}

#[test]
fn ants_leave_most_in_the_best_range() {
    let c = params().climate;
    let best = activity(c.best_from, &c);
    assert_eq!(best, activity(c.best_to, &c));
    assert!(best > activity(20.0, &c) && activity(20.0, &c) > activity(10.0, &c));
    assert!(best > activity(35.0, &c) && activity(35.0, &c) > activity(40.0, &c));
    for t in [c.coldest - 10.0, c.coldest, c.hottest, c.hottest + 10.0] {
        assert_eq!(activity(t, &c), 0.0);
    }
}

#[test]
fn cold_slows_foraging_and_frost_stops_it() {
    // Room for all at the food: a crowd there would hide what warmth brings.
    let at = |t: f32| {
        delivered(|p| {
            p.climate.temperature = t;
            p.ants.drinking_space = 0.0;
        })
    };
    let (frost, cold, mild) = (at(0.0), at(12.0), at(25.0));
    assert_eq!(frost, 0);
    assert!(cold > 0 && 2 * cold < mild, "{cold} {mild}");
}

#[test]
fn ants_already_out_come_home_when_it_freezes() {
    let map: Map = toml::from_str(
        r#"
name = "Corridor"
width = 300.0
height = 80.0
nest = { position = [30.0, 40.0], radius = 15.0 }
food = [{ position = [270.0, 40.0], radius = 15.0, amount = 100000 }]
"#,
    )
    .unwrap();
    let mut p = params();
    p.ants.scout_rate = 30.0;
    let mut sim = Simulation::new(map, 4.0, p.clone(), Some(3)).unwrap();
    let outside = |sim: &Simulation| {
        let s = sim.stats();
        s.searching + s.carrying + s.homing
    };
    let run = |sim: &mut Simulation, minutes: usize| {
        for _ in 0..(minutes * 60 * 20) {
            sim.step(0.05);
        }
    };
    run(&mut sim, 20);
    let before = outside(&sim);
    p.climate.temperature = 0.0;
    sim.set_params(p).unwrap();
    run(&mut sim, 120);
    let after = outside(&sim);
    assert!(before > 20 && after * 20 < before, "{before} {after}");
}

#[test]
fn the_temperature_follows_the_hour() {
    let mut c = params().climate;
    let at = |c: &_, h: f64| temperature(h * 3600.0, c);
    assert_eq!(at(&c, 0.0), at(&c, 7.0));
    c.day_night = true;
    let to_hottest = f64::from(c.hottest_hour - c.start_hour);
    let close = |a: f32, b: f32| (a - b).abs() < 0.01;
    assert!(close(at(&c, to_hottest), c.temperature + c.swing));
    assert!(close(at(&c, to_hottest + 12.0), c.temperature - c.swing));
    assert!(close(at(&c, 0.0), at(&c, 24.0)));
    assert!(close(hour(20.0 * 3600.0, &c), (c.start_hour + 20.0) % 24.0));
}

#[test]
fn climate_is_checked() {
    let bad = |change: fn(&mut ForageParams)| {
        let mut p = params();
        change(&mut p);
        p.validate().is_err()
    };
    assert!(params().validate().is_ok());
    assert!(bad(|p| p.climate.temperature = f32::NAN));
    assert!(bad(|p| p.climate.quickening = 0.0));
    assert!(bad(|p| p.climate.swing = -1.0));
    assert!(bad(|p| p.climate.best_from = p.climate.coldest));
    assert!(bad(|p| p.climate.best_to = p.climate.best_from - 1.0));
    assert!(bad(|p| p.climate.hottest = f32::INFINITY));
    assert!(bad(|p| p.climate.reference = p.climate.coldest));
    assert!(bad(|p| p.climate.start_hour = 25.0));
}
