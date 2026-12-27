//! Bench: loading, counting, verdicts and report.

use forage_bench::{report, run_all, run_once, Check, Expectation, Experiment, RunResult, Runs};
use forage_core::{ForageParams, Vec2};

const SMALL: &str = r#"
name = "Small"
assumptions = "none"
runs = 3
ants = 40
minutes = 2.0
count_from = 0.5
step = 0.05
cell_size = 4.0
checks = [{ published = "p", source = "s", expect = { kind = "rate", min = 1.0, max = 9999.0 } }]

[arena]
width = 200.0
height = 60.0
nest = { position = [30.0, 30.0], radius = 15.0 }
food = [{ position = [170.0, 30.0], radius = 15.0, amount = 10000 }]

[count]
kind = "loads"
first = [170.0, 30.0]
second = [30.0, 30.0]
"#;

fn params() -> ForageParams {
    let mut params: ForageParams =
        toml::from_str(include_str!("../../../config/default.toml")).unwrap();
    // Every worker forages at once and never stops.
    params.ants.forager_share = 1.0;
    params.ants.scout_rate = 1e6;
    params.ants.drink_time = 0.0;
    params.ants.unload_time = 0.0;
    params.ants.full_loads = 0.0;
    params.ants.contact_time = 0.0;
    params.ants.drinking_space = 0.0;
    params
}

fn result(first: u32, second: u32) -> RunResult {
    RunResult { first, second }
}

fn check(expect: Expectation) -> Check {
    Check {
        published: "p".into(),
        source: "s".into(),
        expect,
    }
}

#[test]
fn experiments_of_the_repository_load() {
    let directory = concat!(env!("CARGO_MANIFEST_DIR"), "/../../experiments");
    let mut count = 0;
    for entry in std::fs::read_dir(directory).unwrap() {
        let experiment = Experiment::load(&entry.unwrap().path()).unwrap();
        assert!(experiment.runs >= 12, "{}", experiment.name);
        count += 1;
    }
    assert_eq!(count, 13);
}

#[test]
fn wrong_experiments_are_rejected() {
    assert!(Experiment::parse(SMALL).is_ok());
    for (from, to, problem) in [
        ("count_from = 0.5", "count_from = 2.0", "count_from"),
        ("runs = 3", "runs = 0", "runs"),
        ("step = 0.05", "step = 0.0", "step"),
        ("min = 1.0", "min = 99999.0", "expect.max"),
        ("cell_size = 4.0", "cell_size = 4.0\ntypo = 1", "typo"),
        // The nest is in a wall.
        (
            "[count]",
            "open = [{ kind = \"circle\", center = [170.0, 30.0], radius = 20.0 }]\n[count]",
            "",
        ),
    ] {
        let text = SMALL.replace(from, to);
        // `open` belongs to [arena]: move the line there.
        let text = if to.starts_with("open") {
            SMALL.replace(
                "[arena]\n",
                &format!("[arena]\n{}", to.replace("[count]", "")),
            )
        } else {
            text
        };
        let error = Experiment::parse(&text).unwrap_err();
        assert!(error.contains(problem), "{problem}: {error}");
    }
}

#[test]
fn loads_are_counted_on_the_nearest_side() {
    let result = run_once(&Experiment::parse(SMALL).unwrap(), &params(), 1).unwrap();
    assert!(result.first > 0);
    assert_eq!(result.second, 0);
}

#[test]
fn crossings_are_counted_in_both_directions() {
    let loads = Experiment::parse(SMALL).unwrap();
    let lines = "kind = \"crossings\"\nfirst = [[100.0, 0.0], [100.0, 60.0]]\nsecond = [[100.0, 70.0], [100.0, 90.0]]\n";
    let start = SMALL.find("kind = \"loads\"").unwrap();
    let crossings = Experiment::parse(&format!("{}{lines}", &SMALL[..start])).unwrap();
    let loads = run_once(&loads, &params(), 1).unwrap();
    let crossings = run_once(&crossings, &params(), 1).unwrap();
    assert_eq!(crossings.second, 0);
    assert!(
        crossings.first as f32 > 1.5 * loads.first as f32,
        "{crossings:?} {loads:?}"
    );
}

#[test]
fn late_food_appears_on_time() {
    let late = SMALL
        .replace(
            "food = [{",
            "food = []\n[[late_food]]\nminute = 1.0\nfood = {",
        )
        .replace("amount = 10000 }]", "amount = 10000 }");
    let mut late = Experiment::parse(&late).unwrap();
    let mut loads = |minute: f32| {
        late.late_food[0].minute = minute;
        run_once(&late, &params(), 1).unwrap().first
    };
    let (start, middle, end) = (loads(0.0), loads(1.0), loads(1.8));
    assert!(start > middle && middle > end, "{start} {middle} {end}");
}

#[test]
fn results_do_not_depend_on_the_number_of_threads() {
    let experiments = [Experiment::parse(SMALL).unwrap()];
    let one = run_all(&experiments, &params(), 1).unwrap();
    assert_eq!(one, run_all(&experiments, &params(), 3).unwrap());
    assert_eq!(one[0].len(), 3);
    assert_ne!(one[0][0], one[0][1], "each run has its own seed");
}

#[test]
fn verdicts_follow_the_publication() {
    let one_side = |runs| check(Expectation::OneSide { share: 0.667, runs });
    let first_side = |runs| check(Expectation::FirstSide { share: 0.667, runs });
    let runs = [result(90, 10), result(10, 90), result(50, 50)];
    assert!(one_side(Runs::Most).verdict(&runs, 1.0).agrees);
    assert!(!one_side(Runs::All).verdict(&runs, 1.0).agrees);
    assert!(one_side(Runs::All).verdict(&runs[..2], 1.0).agrees);
    let verdict = first_side(Runs::Most).verdict(&runs, 1.0);
    assert!(!verdict.agrees);
    assert_eq!(verdict.simulated, "1 of 3 runs");
    let both_sides = check(Expectation::BothSides {
        share: 0.667,
        runs: Runs::Most,
    });
    assert_eq!(both_sides.verdict(&runs, 1.0).simulated, "1 of 3 runs");
    // Half of the runs is not most of them; a run without events agrees with nothing.
    assert!(!first_side(Runs::Most).verdict(&runs[..2], 1.0).agrees);
    assert!(!one_side(Runs::All).verdict(&[result(0, 0)], 1.0).agrees);
    // 90, 10 and 50 %: 50 % on average.
    let leader = |min, max| check(Expectation::Leader { min, max });
    assert!(leader(0.49, 0.51).verdict(&runs, 1.0).agrees);
    assert!(!leader(0.55, 0.7).verdict(&runs, 1.0).agrees);
    let rate = check(Expectation::Rate {
        min: 40.0,
        max: 60.0,
    });
    assert!(rate.verdict(&runs, 2.0).agrees);
    assert!(!rate.verdict(&runs, 1.0).agrees);
}

#[test]
fn the_report_shows_failures() {
    let mut experiment = Experiment::parse(SMALL).unwrap();
    experiment.checks.push(check(Expectation::FirstSide {
        share: 0.667,
        runs: Runs::All,
    }));
    let results = vec![vec![result(10, 90), result(0, 0)]];
    let page = report::markdown(&[experiment.clone()], &results);
    assert_eq!(
        report::score(&[experiment.clone()], &results, false),
        (1, 2)
    );
    assert_eq!(report::score(&[experiment.clone()], &results, true), (0, 0));
    assert!(!page.contains("## Exam"), "{page}");
    let mut exam = experiment.clone();
    exam.exam = true;
    let both = [experiment, exam];
    let page = report::markdown(&both, &[results[0].clone(), results[0].clone()]);
    assert!(
        page.contains("1 of 2 published results are reproduced"),
        "{page}"
    );
    assert!(
        page.contains("1 of 2 published results are predicted"),
        "{page}"
    );
    assert!(page.contains("1 of 2 published results"), "{page}");
    assert!(page.contains("| 0 of 2 runs | **no** |"), "{page}");
    assert!(page.contains("run by run: 10, none"), "{page}");
}

#[test]
fn drinking_ants_are_counted_at_the_leading_source() {
    let mut experiment = Experiment::parse(SMALL).unwrap();
    let mut params = params();
    params.ants.drink_time = 30.0;
    let ends = (Vec2::new(0.0, 0.0), Vec2::new(1.0e6, 0.0));
    experiment.minutes = 12.0;
    let share = |first: Vec2, second: Vec2| {
        let mut experiment = experiment.clone();
        experiment.count = forage_bench::Count::Drinking { first, second };
        run_once(&experiment, &params, 1).unwrap().first_share()
    };
    // Every ant drinks near the same place: it leads, whichever side it is on.
    assert_eq!(share(ends.0, ends.1), Some(1.0));
    assert_eq!(share(ends.1, ends.0), Some(1.0));
}

#[test]
fn late_food_can_wait_for_the_first_drink() {
    let mut experiment = Experiment::parse(SMALL).unwrap();
    experiment.minutes = 12.0;
    experiment.count_from = 0.0;
    let (near, far) = (Vec2::new(170.0, 30.0), Vec2::new(110.0, 30.0));
    experiment.count = forage_bench::Count::DrinkingAt {
        first: far,
        second: near,
    };
    let mut food = experiment.arena.food[0].clone();
    food.position = far;
    food.places = Some(2);
    experiment.late_food = vec![forage_bench::LateFood {
        minute: 1.0,
        after_first_drink: true,
        food,
    }];
    let mut params = params();
    params.ants.drink_time = 30.0;
    let share = |experiment: &Experiment| run_once(experiment, &params, 1).unwrap().first_share();
    assert!(share(&experiment).unwrap() > 0.0);
    // Nobody ever drinks: it never comes.
    experiment.late_food[0].food.position = near;
    experiment.arena.food.clear();
    assert_eq!(share(&experiment), None);
}
