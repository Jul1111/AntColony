# AntColony

Interactive visualization of **Ant Colony Optimization** (ACO) applied to the
travelling salesman problem, written in Rust with a [Bevy](https://bevyengine.org) GUI.

Reference: [Algorithme de colonies de fourmis (Wikipedia)](https://fr.wikipedia.org/wiki/Algorithme_de_colonies_de_fourmis)

## Goals

- Watch ants build tours step by step and pheromone trails emerge in real time.
- Compare ACO variants: **Ant Colony System** and **MAX-MIN Ant System**.
- Fully configuration driven: no hardcoded values, everything lives in `config/*.toml`.
- Evolvable architecture: new variants, instance generators or views plug in behind traits.

## Layout

| Crate | Role |
|-------|------|
| `crates/aco_core` | Pure algorithm: instances, pheromones, ants, variants. No GUI dependency. |
| `crates/aco_viz`  | Bevy application: config loading, simulation driver, rendering, UI. |

## Decisions

Accepted architectural choices are logged in [`docs/decisions.md`](docs/decisions.md).

## Run

```sh
cargo run --release -p aco_viz                      # embedded config/default.toml
cargo run --release -p aco_viz -- --config my.toml  # custom config (or ACO_CONFIG=my.toml)
```

Default shortcuts (see `[keys]`): `Space` play/pause, `S` step, `R` reset, `N` new cities.

## Status

Work in progress — see open pull requests.
