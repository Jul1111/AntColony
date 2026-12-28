//! Replay of published experiments, run headless.

use std::time::Duration;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use forage_bench::{run_once, Count, Experiment};
use forage_core::{Edit, Vec2};
use forage_viz::config::AppConfig;
use forage_viz::experiments::{sides, CurrentReplay, Experiments, Replay, FIRST_SEED};
use forage_viz::maps_plugin::{MapRequest, MapsPlugin};
use forage_viz::menu::{Leave, Menu, MenuPlugin, MenuRequest, Page, Screen};
use forage_viz::simulation::{Sim, SimCommand, SimulationPlugin};

fn app() -> App {
    let config = AppConfig::embedded().unwrap();
    let sim = Sim::from_config(&config).unwrap();
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(config.ui)
        .insert_resource(config.keys)
        .insert_resource(config.maps)
        .insert_resource(config.world)
        .insert_resource(config.render)
        .insert_resource(config.simulation)
        .insert_resource(sim)
        .add_plugins((SimulationPlugin, MapsPlugin, MenuPlugin));
    app.update();
    app
}

/// An experiment that ends after `minutes`, counting from the start.
fn short(name: &str, minutes: f32) -> Experiment {
    let all = Experiments::bundled().0;
    let mut experiment = all.into_iter().find(|e| e.name == name).unwrap();
    experiment.minutes = minutes;
    experiment.count_from = 0.0;
    experiment
}

fn start(app: &mut App, experiment: &Experiment) {
    send(app, SimCommand::Replay(Box::new(experiment.clone())));
    send(app, SimCommand::SetPaused(false));
}

fn send<M: Message>(app: &mut App, message: M) {
    app.world_mut().write_message(message);
    app.update();
}

fn replay(app: &App) -> &Replay {
    app.world().resource::<CurrentReplay>().0.as_ref().unwrap()
}

fn sim(app: &App) -> &Sim {
    app.world().resource::<Sim>()
}

fn paused(app: &App) -> bool {
    app.world().resource::<Time<Virtual>>().is_paused()
}

/// Runs until the experiment pauses at its end.
fn finish(app: &mut App) {
    for _ in 0..10_000 {
        app.update();
        if paused(app) {
            return;
        }
    }
    panic!("the experiment never ends");
}

#[test]
fn every_experiment_of_the_folder_is_bundled() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../experiments");
    let mut files: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| Experiment::load(&entry.unwrap().path()).unwrap().name)
        .collect();
    let mut bundled: Vec<String> = Experiments::bundled()
        .0
        .into_iter()
        .map(|e| e.name)
        .collect();
    files.sort();
    bundled.sort();
    assert_eq!(files, bundled);
}

#[test]
fn a_replay_counts_like_the_bench() {
    let params = AppConfig::embedded().unwrap().forage_params();
    // One of each way to count, and one with food that comes late.
    for name in [
        "Bridge with two equal branches",
        "Two identical sources",
        "T-maze, 9 drinking holes per feeder",
        "T-maze, 1 hole, then 3 on the other side",
    ] {
        let mut experiment = short(name, 12.0);
        for late in &mut experiment.late_food {
            late.minute = late.minute.min(4.0);
        }
        let expected = run_once(&experiment, &params, FIRST_SEED).unwrap();
        assert!(expected.first + expected.second > 0, "{name}");
        let mut app = app();
        start(&mut app, &experiment);
        send(&mut app, SimCommand::SetSpeed(60.0));
        finish(&mut app);
        assert_eq!(replay(&app).result(), expected, "{name}");
        assert!(replay(&app).is_over(sim(&app)));
        // It can go on, but nothing more is counted.
        send(&mut app, SimCommand::SetPaused(false));
        (0..20).for_each(|_| app.update());
        assert!(!paused(&app));
        assert_eq!(replay(&app).result(), expected, "{name}");
    }
}

#[test]
fn restarting_counts_again_and_can_be_undone() {
    let mut app = app();
    start(&mut app, &short("Bridge with two equal branches", 60.0));
    send(&mut app, SimCommand::SetSpeed(60.0));
    (0..150).for_each(|_| app.update());
    send(&mut app, SimCommand::SetPaused(true));
    let counted = replay(&app).result();
    assert!(counted.first + counted.second > 0);
    let seed = sim(&app).seed();
    send(&mut app, SimCommand::NewSeed);
    assert_ne!(sim(&app).seed(), seed);
    assert_eq!(replay(&app).result(), Default::default());
    send(&mut app, SimCommand::ResumeRun);
    assert_eq!(replay(&app).result(), counted);
    assert_eq!(sim(&app).seed(), seed);
}

#[test]
fn a_change_by_hand_stops_the_counting_until_a_restart() {
    let experiment = short("Bridge with two equal branches", 60.0);
    let mut app = app();
    start(&mut app, &experiment);
    let published = sim(&app).edited_map("");
    let position = published.nest.position;
    let mut params = sim(&app).params().clone();
    params.ants.speed *= 2.0;
    send(&mut app, SimCommand::SetParams(params.clone()));
    send(
        &mut app,
        SimCommand::Edit(Edit::PaintWalls {
            center: position + Vec2::new(60.0, 0.0),
            radius: 5.0,
        }),
    );
    assert!(replay(&app).altered);
    assert_ne!(sim(&app).edited_map(""), published);
    send(&mut app, SimCommand::Reset);
    assert!(!replay(&app).altered);
    assert_eq!(sim(&app).edited_map(""), published);
    assert_ne!(sim(&app).params().ants.speed, params.ants.speed);
    assert_eq!(sim(&app).params().ants.count, experiment.ants);
}

#[test]
fn late_food_is_not_an_unsaved_edit() {
    let mut experiment = short("Poor source first, rich one later", 30.0);
    experiment.late_food[0].minute = 0.1;
    experiment.late_food[0].after_first_drink = false;
    let sources = experiment.arena.food.len();
    let mut app = app();
    start(&mut app, &experiment);
    (0..200).for_each(|_| app.update());
    assert_eq!(sim(&app).world().food.len(), sources + 1);
    assert!(!sim(&app).has_unsaved_edits());
    send(&mut app, SimCommand::SetPaused(true));
    send(&mut app, SimCommand::Reset);
    assert_eq!(sim(&app).world().food.len(), sources);
}

#[test]
fn leaving_an_experiment_gives_the_parameters_back() {
    let mut app = app();
    let mut params = sim(&app).params().clone();
    params.ants.speed *= 2.0;
    params.ants.count = 77;
    send(&mut app, SimCommand::SetParams(params.clone()));
    let experiment = short("Two identical sources", 30.0);
    start(&mut app, &experiment);
    // An experiment always uses the parameters of the report.
    assert_eq!(sim(&app).params().ants.count, experiment.ants);
    assert_ne!(sim(&app).params().ants.speed, params.ants.speed);
    // Also from one experiment to another.
    start(&mut app, &short("Bridge with two equal branches", 30.0));
    send(&mut app, MapRequest::NewEmpty);
    app.update();
    assert!(app.world().resource::<CurrentReplay>().0.is_none());
    assert_eq!(*sim(&app).params(), params);
}

#[test]
fn an_experiment_starts_from_the_menu() {
    let mut app = app();
    send(&mut app, MenuRequest::Show(Page::Experiments));
    assert_eq!(app.world().resource::<Menu>().page, Page::Experiments);
    let name = "Bridge with a short and a long branch";
    send(&mut app, MenuRequest::Leave(Leave::Replay(name.into())));
    (0..5).for_each(|_| app.update());
    assert_eq!(app.world().resource::<Menu>().screen, Screen::Playing);
    assert_eq!(replay(&app).experiment.name, name);
    assert_eq!(sim(&app).map().name, name);
}

#[test]
fn sides_are_told_by_their_place() {
    let line = |x: f32, y: f32| [Vec2::new(x, y - 1.0), Vec2::new(x, y + 1.0)];
    let crossings = |first, second| sides(&Count::Crossings { first, second });
    assert_eq!(crossings(line(5.0, 9.0), line(5.0, 1.0)), ["Top", "Bottom"]);
    assert_eq!(crossings(line(5.0, 1.0), line(5.0, 9.0)), ["Bottom", "Top"]);
    let (first, second) = (Vec2::new(1.0, 5.0), Vec2::new(9.0, 5.0));
    assert_eq!(sides(&Count::Loads { first, second }), ["Left", "Right"]);
}
