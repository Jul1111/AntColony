//! Command line of the bench.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use forage_bench::{report, run_all, BenchError, Experiment};
use forage_core::ForageParams;

const DEFAULTS: &str = include_str!("../../../config/default.toml");
const USAGE: &str = "usage: forage_bench [options]
  --experiments <dir>  experiments to run (default: experiments)
  --only <text>        only those whose file name contains <text>
  --runs <n>           number of runs, instead of the one of each experiment
  --config <path>      parameters that replace those of config/default.toml
  --report <path>      also write the comparison to this file";

struct Options {
    experiments: PathBuf,
    only: Option<String>,
    runs: Option<u64>,
    config: Option<PathBuf>,
    report: Option<PathBuf>,
}

fn options(mut args: impl Iterator<Item = String>) -> Result<Options, BenchError> {
    let mut options = Options {
        experiments: "experiments".into(),
        only: None,
        runs: None,
        config: None,
        report: None,
    };
    while let Some(name) = args.next() {
        let usage = |problem: &str| BenchError::Usage(format!("{name}: {problem}\n{USAGE}"));
        if name == "--help" {
            return Err(BenchError::Usage(USAGE.into()));
        }
        let mut value = || args.next().ok_or_else(|| usage("needs a value"));
        match name.as_str() {
            "--experiments" => options.experiments = value()?.into(),
            "--only" => options.only = Some(value()?),
            "--config" => options.config = Some(value()?.into()),
            "--report" => options.report = Some(value()?.into()),
            "--runs" => {
                let runs = value()?.parse().ok().filter(|&n| n > 0);
                options.runs = Some(runs.ok_or_else(|| usage("must be a positive number"))?);
            }
            _ => return Err(usage("unknown option")),
        }
    }
    Ok(options)
}

fn read(path: &Path) -> Result<String, BenchError> {
    std::fs::read_to_string(path).map_err(|source| BenchError::Io {
        path: path.into(),
        source,
    })
}

/// Default parameters, with those of the `config` file instead where it has some.
fn params(config: Option<&Path>) -> Result<ForageParams, BenchError> {
    let path = config.unwrap_or(Path::new("config/default.toml"));
    let invalid = |message: String| BenchError::Invalid {
        path: path.into(),
        message,
    };
    let parse = |text: &str| {
        text.parse::<toml::Table>()
            .map_err(|e| invalid(e.to_string()))
    };
    let mut table = parse(DEFAULTS)?;
    if let Some(config) = config {
        let custom = parse(&read(config)?)?;
        for section in ["ants", "pheromones", "climate", "colony"] {
            let changes = custom.get(section).and_then(|s| s.as_table());
            let target = table.get_mut(section).and_then(|s| s.as_table_mut());
            if let (Some(changes), Some(target)) = (changes, target) {
                target.extend(changes.clone());
            }
        }
    }
    let params: ForageParams = table.try_into().map_err(|e| invalid(e.to_string()))?;
    params.validate().map_err(|e| invalid(e.to_string()))?;
    Ok(params)
}

/// The experiments of the directory, in the order of their file names.
fn experiments(options: &Options) -> Result<Vec<Experiment>, BenchError> {
    let directory = &options.experiments;
    let io = |source| BenchError::Io {
        path: directory.clone(),
        source,
    };
    let mut paths = std::fs::read_dir(directory)
        .and_then(|entries| {
            entries
                .map(|entry| entry.map(|e| e.path()))
                .collect::<Result<Vec<_>, _>>()
        })
        .map_err(io)?;
    paths.retain(|path| {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        name.ends_with(".toml") && options.only.as_ref().is_none_or(|o| name.contains(o))
    });
    paths.sort();
    if paths.is_empty() {
        return Err(BenchError::Usage(format!(
            "{}: no experiment to run",
            directory.display()
        )));
    }
    paths
        .iter()
        .map(|path| {
            let mut experiment = Experiment::load(path)?;
            experiment.runs = options.runs.unwrap_or(experiment.runs);
            Ok(experiment)
        })
        .collect()
}

fn run() -> Result<(), BenchError> {
    let options = options(std::env::args().skip(1))?;
    let params = params(options.config.as_deref())?;
    let experiments = experiments(&options)?;
    // One core stays free for the rest of the computer.
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let runs: u64 = experiments.iter().map(|e| e.runs).sum();
    eprintln!("{} experiments, {runs} runs...", experiments.len());
    let results = run_all(&experiments, &params, cores.saturating_sub(1))?;
    let page = report::markdown(&experiments, &results);
    println!("{page}");
    if let Some(path) = options.report {
        std::fs::write(&path, &page).map_err(|source| BenchError::Io { path, source })?;
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
