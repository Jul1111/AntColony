//! Following one ant.

use forage_core::{AntState, Simulation, Vec2};
use forage_viz::config::{AppConfig, EditTool};
use forage_viz::editor::{edits_for, Button, EditorState};
use forage_viz::follow::{activity, nearest, Fate, Followed};
use forage_viz::simulation::Sim;

const DT: f32 = 0.05;

fn run(sim: &mut Simulation, seconds: f32) {
    for _ in 0..(seconds / DT) as usize {
        sim.step(DT);
    }
}

/// The startup simulation once ants are out, with `change` made to its config.
fn colony(change: impl Fn(&mut AppConfig)) -> (Simulation, AppConfig) {
    let mut config = AppConfig::embedded().unwrap();
    change(&mut config);
    let mut sim = Sim::from_config(&config).unwrap().0;
    run(&mut sim, 120.0);
    (sim, config)
}

/// Follows an ant that is out of the nest.
fn follow(sim: &Simulation) -> Followed {
    let ant = sim.ants().iter().find(|a| a.state != AntState::Resting);
    let mut followed = Followed::default();
    followed.pick(ant.expect("an ant is out").id, sim);
    followed
}

#[test]
fn the_nearest_ant_out_of_the_nest_is_picked() {
    let (sim, _) = colony(|_| {});
    let ant = sim
        .ants()
        .iter()
        .find(|a| a.state != AntState::Resting)
        .unwrap();
    assert_eq!(
        nearest(&sim, ant.position, 5.0).unwrap().position,
        ant.position
    );
    assert!(nearest(&sim, Vec2::splat(-500.0), 5.0).is_none());
    let nest = sim.world().nest.position;
    let picked = nearest(&sim, nest, 1000.0).unwrap();
    assert_ne!(picked.state, AntState::Resting);
    assert_ne!(activity(picked), "In the nest");
}

#[test]
fn ids_are_unique() {
    let (sim, _) = colony(|_| {});
    let mut ids: Vec<_> = sim.ants().iter().map(|a| a.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), sim.ants().len());
}

#[test]
fn the_way_of_the_ant_is_kept_until_the_nest() {
    let (mut sim, config) = colony(|_| {});
    let mut followed = follow(&sim);
    let mut longest = 0;
    let mut cleared = false;
    for _ in 0..(1200.0 / DT) as usize {
        sim.step(DT);
        if followed.update(&sim, &config.follow) != Fate::Fine {
            break;
        }
        let ant = followed.find(&sim).unwrap();
        cleared |= ant.state == AntState::Resting && longest > 0;
        assert_eq!(ant.state == AntState::Resting, followed.path().len() == 0);
        longest = longest.max(followed.path().len());
        assert!(followed.path().len() <= config.follow.path_points);
    }
    assert!(longest > 10, "{longest}");
    assert!(cleared, "the ant came home");
}

#[test]
fn a_restart_lets_the_ant_go() {
    let (mut sim, config) = colony(|_| {});
    let mut followed = follow(&sim);
    sim.reset();
    assert_eq!(followed.update(&sim, &config.follow), Fate::Gone);
    assert_eq!(followed, Followed::default());
    assert_eq!(followed.update(&sim, &config.follow), Fate::Fine);
}

#[test]
fn a_dead_ant_is_reported_once() {
    let (mut sim, config) = colony(|_| {});
    let mut followed = follow(&sim);
    let mut params = sim.params().clone();
    params.colony.lifespan_days = 0.0001;
    sim.set_params(params).unwrap();
    let mut deaths = 0;
    for _ in 0..(600.0 / DT) as usize {
        sim.step(DT);
        deaths += usize::from(followed.update(&sim, &config.follow) == Fate::Died);
    }
    assert_eq!((deaths, followed.ant), (1, None));
}

#[test]
fn the_follow_tool_does_not_change_the_map() {
    let mut state = EditorState::from(AppConfig::embedded().unwrap().editor);
    state.tool = EditTool::Follow;
    for button in [Button::Primary, Button::Secondary] {
        assert!(edits_for(&state, button, Vec2::splat(50.0), None).is_empty());
    }
}

#[test]
fn the_close_view_must_be_drawable() {
    use forage_viz::config::ConfigOrigin;
    for wrong in [
        "magnifier_size = [0.0, 160.0]",
        "magnifier_size = [9000.0, 160.0]",
        "magnifier_width = 0.0",
        "others_opacity = 1.5",
        "line_width = 0.0",
    ] {
        let text = format!("[follow]\n{wrong}\n");
        let error = AppConfig::parse(&text, ConfigOrigin::Embedded).unwrap_err();
        assert!(error.to_string().contains("follow."), "{wrong}: {error}");
    }
}
