//! Writes the comparison.

use std::fmt::Write;

use crate::experiment::Experiment;
use crate::run::RunResult;

/// Number of checks that agree with the publications, and number of checks, for the
/// experiments of the exam or for the others.
pub fn score(experiments: &[Experiment], results: &[Vec<RunResult>], exam: bool) -> (usize, usize) {
    let verdicts: Vec<bool> = experiments
        .iter()
        .zip(results)
        .filter(|(e, _)| e.exam == exam)
        .flat_map(|(e, r)| {
            e.checks
                .iter()
                .map(|c| c.verdict(r, e.minutes - e.count_from).agrees)
        })
        .collect();
    (verdicts.iter().filter(|&&ok| ok).count(), verdicts.len())
}

/// Writes the table of the checks of the experiments of the exam, or of the others.
fn table(page: &mut String, experiments: &[Experiment], results: &[Vec<RunResult>], exam: bool) {
    page.push_str("| Experiment | Published | Simulated | Agrees |\n|---|---|---|---|\n");
    let chosen = experiments
        .iter()
        .zip(results)
        .filter(|(e, _)| e.exam == exam);
    for (experiment, runs) in chosen {
        for check in &experiment.checks {
            let verdict = check.verdict(runs, experiment.minutes - experiment.count_from);
            let _ = writeln!(
                page,
                "| {} | [{}]({}) | {} | {} |",
                experiment.name,
                check.published,
                check.source,
                verdict.simulated,
                if verdict.agrees { "yes" } else { "**no**" }
            );
        }
    }
}

/// The comparison as a Markdown page.
pub fn markdown(experiments: &[Experiment], results: &[Vec<RunResult>]) -> String {
    let mut page = String::new();
    let (agreeing, checks) = score(experiments, results, false);
    // Writing to a String cannot fail.
    let _ = write!(
        page,
        "# Validation\n\n\
         Published experiments on *Lasius niger*, replayed by the simulation. Written by\n\
         `cargo run --release -p forage_bench -- --report docs/validation.md`: do not edit.\n\n\
         **{agreeing} of {checks} published results are reproduced.** Some parameters were\n\
         chosen with these experiments.\n\n"
    );
    table(&mut page, experiments, results, false);
    if experiments.iter().any(|e| e.exam) {
        let (agreeing, checks) = score(experiments, results, true);
        let _ = write!(
            page,
            "\n## Exam\n\n\
             **{agreeing} of {checks} published results are predicted.** These experiments must\n\
             never be used to choose parameters.\n\n"
        );
        table(&mut page, experiments, results, true);
    }
    page.push_str("\n## Details\n");
    for (experiment, runs) in experiments.iter().zip(results) {
        let shares: Vec<String> = runs
            .iter()
            .map(|r| {
                r.first_share()
                    .map_or("none".into(), |s| format!("{:.0}", 100.0 * s))
            })
            .collect();
        let _ = write!(
            page,
            "\n### {}\n\n\
             - {} runs of {} minutes with {} ants, counted from minute {}.\n\
             - Percentage on the first side, run by run: {}.\n\
             - Assumptions: {}\n",
            experiment.name,
            experiment.runs,
            experiment.minutes,
            experiment.ants,
            experiment.count_from,
            shares.join(", "),
            experiment.assumptions.trim()
        );
    }
    page
}
