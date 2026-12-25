# AntColony

Interactive simulation of **ant colony foraging**, written in Rust with a
[Bevy](https://bevyengine.org) GUI: ants leave the nest, find food and lay pheromone
trails, and the shortest paths emerge.

Reference: [Algorithme de colonies de fourmis (Wikipedia)](https://fr.wikipedia.org/wiki/Algorithme_de_colonies_de_fourmis)

## Goals

- Watch ants explore freely, find food and bring it home, with two pheromone fields (home / food).
- Edit the world with the mouse (walls, food, nest) and load predefined maps such as the double bridge.
- Fully configuration driven: no hardcoded values, everything lives in `config/*.toml`.
- Evolvable architecture: independent Bevy plugins, pure simulation crate.

## Layout

| Crate | Role |
|-------|------|
| `crates/forage_core` | Pure foraging simulation: world, ants, pheromone fields, maps. No GUI dependency. |
| `crates/forage_viz`  | Bevy application: config loading, rendering, UI. |

Predefined maps live in `maps/` (double bridge, maze, open field). Choose the starting map with
`[simulation] map` in the configuration (a bundled name or a path to a `.toml` map), then switch
maps from the panel. Draw your own with the mouse editor, starting from any map or from
"New empty", and keep it with "Save as": it is written to `[maps] directory` and listed in
the panel.

## Decisions

Accepted architectural choices are logged in [`docs/decisions.md`](docs/decisions.md).

## Run

```sh
cargo run --release -p forage_viz                      # embedded config/default.toml
cargo run --release -p forage_viz -- --config my.toml  # custom config (or ACO_CONFIG=my.toml)
```

Shortcuts (set in `[keys]`): `Space` pause / resume, `→` step one tick while paused, `R` reset.
Every behaviour parameter can be changed live from the panel.

## Status

Work in progress — see open pull requests.
