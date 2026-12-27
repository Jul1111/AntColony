//! Births and deaths of workers.

use forage_core::{AntState, ForageParams, Map, Simulation};

const DT: f32 = 0.05;

/// A colony after `minutes`, with the parameters of `config/default.toml` and `change`.
fn colony(minutes: f32, change: impl Fn(&mut ForageParams)) -> Simulation {
    let map: Map = toml::from_str(
        r#"
name = "Corridor"
width = 200.0
height = 80.0
nest = { position = [40.0, 40.0], radius = 12.0 }
food = [{ position = [150.0, 40.0], radius = 12.0, amount = 100000 }]
"#,
    )
    .unwrap();
    let mut p: ForageParams = toml::from_str(include_str!("../../../config/default.toml")).unwrap();
    p.ants.count = 500;
    change(&mut p);
    let mut sim = Simulation::new(map, 4.0, p, Some(5)).unwrap();
    for _ in 0..(minutes * 60.0 / DT) as usize {
        sim.step(DT);
    }
    sim
}

/// No births.
fn barren(p: &mut ForageParams) {
    p.colony.eggs_per_day = 0.0;
}

#[test]
fn workers_die_at_the_rate_of_their_lifespan() {
    // Two hours of a mean life of one day: exp(-1/12) = 92 % are left.
    let sim = colony(120.0, |p| {
        barren(p);
        p.colony.lifespan_days = 1.0;
        p.colony.outside_risk = 1.0;
        p.ants.count = 4000;
        p.ants.scout_rate = 0.0;
    });
    let left = sim.workers() as f32 / 4000.0;
    assert!((0.905..0.935).contains(&left), "{left}");
    assert_eq!(sim.stats().died as usize, 4000 - sim.workers());
}

#[test]
fn ants_die_more_often_outside() {
    let died = |risk: f32| {
        let sim = colony(60.0, |p| {
            barren(p);
            p.colony.lifespan_days = 2.0;
            p.colony.outside_risk = risk;
            p.ants.forager_share = 1.0;
            p.ants.scout_rate = 60.0;
        });
        sim.stats().died
    };
    let (same, riskier) = (died(1.0), died(20.0));
    assert!(riskier > 2 * same, "{same} {riskier}");
}

#[test]
fn a_fed_colony_raises_more_workers() {
    let born = |fullness: f32| {
        let sim = colony(90.0, |p| {
            p.colony.lifespan_days = 0.0;
            p.colony.eggs_per_day = 5000.0;
            p.colony.brood_days = 0.02;
            p.ants.scout_rate = 0.0;
            p.ants.start_fullness = fullness;
        });
        assert_eq!(sim.workers() as u64, 500 + sim.stats().born);
        sim.stats().born
    };
    let (starved, fed) = (born(0.0), born(1.0));
    // The brood of the start grows up in both.
    assert!((90..=100).contains(&starved), "{starved}");
    assert!(fed > 3 * starved, "{starved} {fed}");
}

#[test]
fn new_workers_go_out_too() {
    let sim = colony(30.0, |p| {
        p.colony.lifespan_days = 0.0;
        p.colony.eggs_per_day = 20_000.0;
        p.colony.brood_days = 0.02;
    });
    let share = sim.params().ants.forager_share;
    let expected = (sim.workers() as f32 * share).round() as usize;
    assert!(sim.workers() > 700, "{}", sim.workers());
    assert!(sim.ants().len().abs_diff(expected) <= 1);
}

#[test]
fn a_colony_can_die_out() {
    let sim = colony(60.0, |p| {
        barren(p);
        p.colony.lifespan_days = 0.001;
    });
    assert_eq!((sim.workers(), sim.ants().len()), (0, 0));
    assert_eq!(sim.stats().resting, 0);
}

#[test]
fn nobody_comes_or_goes_when_turned_off() {
    let sim = colony(30.0, |p| {
        barren(p);
        p.colony.lifespan_days = 0.0;
    });
    let stats = sim.stats();
    assert_eq!((stats.born, stats.died, stats.brood), (0, 0, 0));
    assert_eq!(sim.workers(), 500);
}

#[test]
fn a_restart_brings_everyone_back() {
    let mut sim = colony(20.0, |p| p.colony.lifespan_days = 0.1);
    let (workers, died) = (sim.workers(), sim.stats().died);
    assert!(died > 0);
    let past = sim.set_aside();
    assert_eq!((sim.workers(), sim.stats().died), (500, 0));
    assert!(sim.ants().iter().all(|a| a.state == AntState::Resting));
    sim.resume(past);
    assert_eq!((sim.workers(), sim.stats().died), (workers, died));
}

#[test]
fn births_and_deaths_are_checked() {
    let wrong: [fn(&mut ForageParams); 5] = [
        |p| p.colony.lifespan_days = -1.0,
        |p| p.colony.outside_risk = f32::NAN,
        |p| p.colony.eggs_per_day = -1.0,
        |p| p.colony.brood_days = 0.0,
        |p| p.colony.brood_days = f32::INFINITY,
    ];
    for (index, edit) in wrong.iter().enumerate() {
        let mut p: ForageParams =
            toml::from_str(include_str!("../../../config/default.toml")).unwrap();
        edit(&mut p);
        assert!(p.validate().is_err(), "{index}");
    }
}
