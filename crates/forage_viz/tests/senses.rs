//! What the followed ant feels.

use forage_core::{Ant, AntState, Simulation, Vec2};
use forage_viz::config::AppConfig;
use forage_viz::simulation::Sim;
use forage_viz::ui::Senses;

const DT: f32 = 0.05;

fn colony(seconds: f32) -> Simulation {
    let mut config = AppConfig::embedded().unwrap();
    config.simulation.seed = Some(1);
    let mut sim = Sim::from_config(&config).unwrap().0;
    for _ in 0..(seconds / DT) as usize {
        sim.step(DT);
    }
    sim
}

/// An ant 100 mm to the right of the nest that knows where it is.
fn beside(sim: &Simulation, heading: f32) -> Ant {
    let nest = sim.world().nest.position;
    Ant::new(nest + Vec2::new(100.0, 0.0), heading, nest)
}

#[test]
fn the_nest_is_seen_from_the_ant() {
    use std::f32::consts::{FRAC_PI_2, PI};
    let sim = colony(0.0);
    for (heading, left) in [(PI, 0.0), (FRAC_PI_2, FRAC_PI_2), (-FRAC_PI_2, -FRAC_PI_2)] {
        let senses = Senses::of(&beside(&sim, heading), &sim);
        let (angle, distance) = senses.nest.unwrap();
        assert!((angle - left).abs() < 1e-3, "{heading}: {angle}");
        assert!((distance - 100.0).abs() < 1e-3);
        assert_eq!((angle, 0.0), (senses.real_nest, senses.error));
    }
}

#[test]
fn a_wrong_belief_shows() {
    let sim = colony(0.0);
    let mut ant = beside(&sim, 0.0);
    ant.home += Vec2::new(0.0, 30.0);
    let senses = Senses::of(&ant, &sim);
    assert!((senses.error - 30.0).abs() < 1e-3);
    assert_ne!(senses.nest.unwrap().0, senses.real_nest);
}

#[test]
fn trails_are_told_by_side() {
    let base = Senses {
        smell: (0.0, 0.0),
        crop: 0.0,
        nest: None,
        real_nest: 0.0,
        error: 0.0,
    };
    let told = |left, right| {
        Senses {
            smell: (left, right),
            ..base
        }
        .trail(0.01)
    };
    assert_eq!(told(0.0, 0.0), "Nothing on either side");
    assert_eq!(told(0.5, 0.1), "Stronger on its left");
    assert_eq!(told(0.1, 0.5), "Stronger on its right");
    assert_eq!(told(0.4, 0.4), "Same on both sides");
}

#[test]
fn the_crop_fills_while_drinking_and_trails_are_smelled() {
    let mut sim = colony(600.0);
    let (mut partly, mut full, mut smelled) = (false, false, false);
    for _ in 0..2000 {
        sim.step(DT);
        for ant in sim.ants() {
            let senses = Senses::of(ant, &sim);
            let empty = ant.state != AntState::Carrying;
            assert!(!empty || senses.crop == 0.0);
            partly |= senses.crop > 0.0 && senses.crop < 1.0;
            full |= senses.crop == 1.0;
            smelled |= senses.smell.0 > 0.1;
            if ant.ignores_trail && !ant.is_inbound() {
                assert_eq!(senses.smell, (0.0, 0.0));
            }
        }
    }
    assert!(partly && full && smelled);
}
