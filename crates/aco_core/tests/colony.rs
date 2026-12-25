//! Integration tests for the colony and its variants.

use aco_core::{
    Colony, ColonyParams, DepositSource, Instance, InstanceConfig, InstanceGenerator, SimRng,
    StepOutcome, VariantConfig,
};
use rand::SeedableRng;

const SEED: u64 = 42;

fn acs() -> VariantConfig {
    VariantConfig::Acs {
        q0: 0.9,
        local_evaporation: 0.1,
    }
}

fn max_min() -> VariantConfig {
    VariantConfig::MaxMin {
        tau_min: 0.01,
        tau_max: 5.0,
        deposit_source: DepositSource::IterationBest,
    }
}

fn params(variant: VariantConfig) -> ColonyParams {
    ColonyParams {
        ant_count: 10,
        alpha: 1.0,
        beta: 3.0,
        evaporation: 0.1,
        deposit: 1.0,
        initial_pheromone: 0.1,
        seed: Some(SEED),
        variant,
    }
}

fn instance(config: InstanceConfig) -> Instance {
    config
        .generate(&mut SimRng::seed_from_u64(SEED))
        .expect("valid instance")
}

fn uniform(count: usize) -> Instance {
    instance(InstanceConfig::Uniform {
        count,
        width: 100.0,
        height: 100.0,
    })
}

fn is_permutation(path: &[usize], n: usize) -> bool {
    let mut seen = vec![false; n];
    path.len() == n
        && path
            .iter()
            .all(|&i| i < n && !std::mem::replace(&mut seen[i], true))
}

#[test]
fn tours_visit_every_node_exactly_once() {
    for variant in [acs(), max_min()] {
        let mut colony = Colony::new(uniform(15), params(variant)).unwrap();
        for _ in 0..5 {
            let report = colony.iterate();
            assert!(is_permutation(report.iteration_best.path(), 15));
        }
    }
}

#[test]
fn an_iteration_takes_exactly_n_steps() {
    let n = 12;
    let mut colony = Colony::new(uniform(n), params(acs())).unwrap();
    for _ in 1..n {
        assert_eq!(colony.step(), StepOutcome::Moved);
    }
    assert!(matches!(colony.step(), StepOutcome::IterationCompleted(_)));
    assert_eq!(colony.iteration(), 1);
}

#[test]
fn same_seed_gives_same_run() {
    let run = || {
        let mut colony = Colony::new(uniform(20), params(max_min())).unwrap();
        (0..10).map(|_| colony.iterate().stats).collect::<Vec<_>>()
    };
    assert_eq!(run(), run());
}

#[test]
fn reset_replays_the_same_run() {
    let mut colony = Colony::new(uniform(20), params(acs())).unwrap();
    let first: Vec<_> = (0..5).map(|_| colony.iterate().stats).collect();
    colony.reset();
    assert_eq!(colony.iteration(), 0);
    assert!(colony.best().is_none());
    let second: Vec<_> = (0..5).map(|_| colony.iterate().stats).collect();
    assert_eq!(first, second);
}

#[test]
fn best_so_far_never_gets_worse() {
    let mut colony = Colony::new(uniform(25), params(acs())).unwrap();
    for _ in 0..30 {
        colony.iterate();
    }
    let history = colony.history();
    assert!(history
        .windows(2)
        .all(|w| w[1].best_so_far <= w[0].best_so_far));
    assert!(history.iter().all(|s| s.best_so_far <= s.iteration_best));
}

#[test]
fn both_variants_find_the_optimal_circle_tour() {
    let count = 12;
    let radius = 10.0;
    let optimum = 2.0 * count as f64 * radius * (std::f64::consts::PI / count as f64).sin();
    for variant in [acs(), max_min()] {
        let circle = instance(InstanceConfig::Circle { count, radius });
        let mut colony = Colony::new(circle, params(variant.clone())).unwrap();
        for _ in 0..50 {
            colony.iterate();
        }
        let best = colony.best().unwrap().length();
        assert!(
            (best - optimum).abs() < 1e-9,
            "{variant:?}: best {best}, optimum {optimum}"
        );
    }
}

#[test]
fn max_min_keeps_pheromones_within_bounds() {
    let mut colony = Colony::new(uniform(15), params(max_min())).unwrap();
    for _ in 0..20 {
        colony.iterate();
        assert!(colony
            .pheromones()
            .edges()
            .all(|(_, _, tau)| (0.01..=5.0).contains(&tau)));
    }
}

#[test]
fn update_params_respawns_ants_when_count_changes() {
    let mut colony = Colony::new(uniform(10), params(acs())).unwrap();
    colony.step();
    let mut changed = params(acs());
    changed.ant_count = 3;
    colony.update_params(changed).unwrap();
    assert_eq!(colony.ants().len(), 3);
    assert!(colony.ants().iter().all(|ant| ant.path().len() == 1));
}

#[test]
fn invalid_params_are_rejected() {
    let mut p = params(acs());
    p.evaporation = 0.0;
    assert!(Colony::new(uniform(5), p).is_err());

    let mut p = params(acs());
    p.ant_count = 0;
    assert!(Colony::new(uniform(5), p).is_err());

    let p = params(VariantConfig::MaxMin {
        tau_min: 2.0,
        tau_max: 1.0,
        deposit_source: DepositSource::BestSoFar,
    });
    assert!(Colony::new(uniform(5), p).is_err());

    let p = params(VariantConfig::Acs {
        q0: 1.5,
        local_evaporation: 0.1,
    });
    assert!(Colony::new(uniform(5), p).is_err());
}

#[test]
fn instance_needs_two_nodes() {
    let one = InstanceConfig::Uniform {
        count: 1,
        width: 1.0,
        height: 1.0,
    };
    assert!(one.generate(&mut SimRng::seed_from_u64(SEED)).is_err());
}

#[test]
fn params_deserialize_from_toml() {
    let toml = r#"
        ant_count = 20
        alpha = 1.0
        beta = 2.0
        evaporation = 0.1
        deposit = 1.0
        initial_pheromone = 0.01

        [variant]
        kind = "max_min"
        tau_min = 0.01
        tau_max = 2.0
        deposit_source = "best_so_far"
    "#;
    let parsed: ColonyParams = toml::from_str(toml).unwrap();
    assert_eq!(parsed.seed, None);
    assert_eq!(
        parsed.variant,
        VariantConfig::MaxMin {
            tau_min: 0.01,
            tau_max: 2.0,
            deposit_source: DepositSource::BestSoFar,
        }
    );
    parsed.validate().unwrap();
}

#[test]
fn unknown_config_keys_are_rejected() {
    let toml = r#"
        ant_count = 20
        alpha = 1.0
        beta = 2.0
        evaporation = 0.1
        deposit = 1.0
        initial_pheromone = 0.01
        typo = 3

        [variant]
        kind = "acs"
        q0 = 0.9
        local_evaporation = 0.1
    "#;
    assert!(toml::from_str::<ColonyParams>(toml).is_err());
}

#[test]
fn layout_kind_and_node_count_match_the_generator() {
    let clusters = InstanceConfig::Clusters {
        clusters: 3,
        per_cluster: 4,
        spread: 5.0,
        width: 100.0,
        height: 100.0,
    };
    assert_eq!(clusters.kind(), aco_core::LayoutKind::Clusters);
    assert_eq!(clusters.node_count(), 12);
    assert_eq!(instance(clusters).len(), 12);
}
