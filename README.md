# AntColony

Interactive simulation of **ant colony foraging**, written in Rust with a
[Bevy](https://bevyengine.org) GUI: ants leave the nest, find food and lay pheromone
trails, and the shortest paths emerge.

Reference: [Algorithme de colonies de fourmis (Wikipedia)](https://fr.wikipedia.org/wiki/Algorithme_de_colonies_de_fourmis)

## Goals

- Watch ants explore freely, find food and bring it home, following a single pheromone trail and
  remembering where the nest is and the way to their food.
- Edit the world with the mouse (walls, food, nest) and load predefined maps such as the double bridge.
- Fully configuration driven: no hardcoded values, everything lives in `config/*.toml`.
- Evolvable architecture: independent Bevy plugins, pure simulation crate.

## Layout

| Crate | Role |
|-------|------|
| `crates/forage_core` | Pure foraging simulation: world, ants, pheromone fields, maps. No GUI dependency. |
| `crates/forage_viz`  | Bevy application: config loading, rendering, UI. |
| `crates/forage_bench` | Replays published experiments without a window and compares the results. |

Predefined maps live in `maps/` (double bridge, maze, open field, two sources). Choose the starting map with
`[simulation] map` in the configuration (a bundled name or a path to a `.toml` map), then switch
maps from the home screen, the pause menu or the drawer. Draw your own with the tool bar, starting from any map or from
"New empty", and keep it with "Save as": it is written to `[maps] directory` and listed in
the drawer.

## Decisions

Accepted architectural choices are logged in [`docs/decisions.md`](docs/decisions.md).

## Run

```sh
cargo run --release -p forage_viz                      # embedded config/default.toml
cargo run --release -p forage_viz -- --config my.toml  # custom config (or ACO_CONFIG=my.toml)
```

A custom file only needs the values it changes; the others come from `config/default.toml`.

Distances are in millimetres and times in seconds, with values measured on the black garden ant
(*Lasius niger*) where available. The simulation starts 10 times faster than real life.

Press `F1` for the list of controls (set in `[keys]`). Every behaviour parameter can be changed
live from the drawer (`Tab`). Palettes saved from its Look page go to `[theme] user_palettes`;
the look, speed and tool of the last session are kept in `[settings] file`.

## Validation

```sh
cargo run --release -p forage_bench                                  # every experiment
cargo run --release -p forage_bench -- --only bridge --runs 4        # a quick look
cargo run --release -p forage_bench -- --report docs/validation.md   # update the report
```

The bench replays published experiments on *Lasius niger* and tells which results the simulation
reproduces: see [`docs/validation.md`](docs/validation.md). Each experiment is a TOML file in
`experiments/`, with its source. `--config my.toml` tries other parameters.

Experiments with `exam = true` are scored apart: they must never be used to choose parameters.

## Credits

[Instrument Sans](https://github.com/Instrument/instrument-sans) font (OFL, see `assets/fonts/OFL.txt`) and
[Phosphor](https://phosphoricons.com) icons (MIT).

## Status

Work in progress — see open pull requests.
