//! The line that tells what the colony is doing.

use forage_core::Stats;
use forage_viz::config::AppConfig;
use forage_viz::simulation::Sim;
use forage_viz::ui::story;

fn told(stats: Stats) -> &'static str {
    story(&stats, 100, 0.0, 0.9)
}

#[test]
fn it_follows_the_life_of_a_trail() {
    let start = Stats {
        remaining: 50,
        ..Stats::default()
    };
    assert!(told(start).starts_with("Scouts"));
    let found = Stats {
        carrying: 1,
        ..start
    };
    assert!(told(found).starts_with("Food found"));
    let trail = Stats {
        delivered: 9,
        ..found
    };
    assert!(told(trail).starts_with("Ants follow the trail"));
    assert!(story(&trail, 100, 0.95, 0.9).contains("well fed"));
    let empty = Stats {
        remaining: 0,
        carrying: 0,
        ..trail
    };
    assert!(told(empty).starts_with("All the food is gone"));
}

#[test]
fn it_says_when_nothing_can_happen() {
    assert!(told(Stats::default()).contains("no food"));
    assert!(story(&Stats::default(), 0, 0.0, 0.9).contains("died out"));
}

#[test]
fn a_new_run_starts_with_scouts() {
    let sim = Sim::from_config(&AppConfig::embedded().unwrap()).unwrap().0;
    let text = story(&sim.stats(), sim.workers(), sim.fullness(), 0.9);
    assert!(text.starts_with("Scouts"), "{text}");
}
