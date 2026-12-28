# Architecture

How the code is organised, for those who want to read or change it. The reasons are in
[decisions.md](decisions.md).

```mermaid
flowchart LR
    config[config/default.toml] --> viz
    config --> bench
    maps[maps/*.toml] --> viz
    experiments[experiments/*.toml] --> bench
    core[forage_core<br>the simulation] --> viz[forage_viz<br>the application]
    core --> bench[forage_bench<br>the validation]
    bench -- counting --> viz
    experiments --> viz
    bench --> report[docs/validation.md]
```

## `forage_core`: the simulation

A plain Rust library: no window, no Bevy. One world unit is one millimetre, one time unit is one
second.

| Module | Role |
|---|---|
| `simulation` | The world, the ants and the trail, advanced in fixed steps |
| `ant`, `behavior` | One ant: what it senses, how it steers and walks |
| `memory` | The way to its food that an ant remembers |
| `contacts`, `push` | Ants that meet, and those pushed to another branch |
| `pheromone`, `grid` | The trail: laid, evaporated, sampled |
| `hunger`, `demography`, `climate` | The colony: food reserves, births and deaths, temperature |
| `map`, `world`, `edit` | Maps, what they become, and changes made during a run |
| `params` | Every parameter, read from the configuration |

### One step

1. The temperature adapts the parameters. Workers are born and die.
2. Workers in the nest may leave: more often after a successful return, less often if the colony is fed.
3. Ants that come face to face stop for a moment.
4. Each ant outside steers, walks, remembers, marks the trail, then drinks or unloads if it has arrived.
5. The trail evaporates, and empty food sources disappear.

All draws come from one generator: on one system, a seed always gives the same run.

## `forage_viz`: the application

A set of independent [Bevy](https://bevyengine.org) plugins. They never call each other: they share
**resources** (a state that others read) and **messages** (a request that others answer).

| Plugin | Role |
|---|---|
| `simulation` | Owns the simulation, runs it at the chosen speed, answers `SimCommand` |
| `scene` | Draws the ground, the trail, the ants and the night |
| `ui` | Bars, panels, menus and messages, with [egui](https://www.egui.rs) |
| `view`, `follow`, `editor`, `input` | Mouse and keyboard: move the view, follow an ant, edit the map |
| `experiments` | The published experiment being replayed, counted by `forage_bench` |
| `maps_plugin`, `palettes_plugin`, `settings` | What is saved from one session to the next |
| `stats`, `traffic`, `capture` | Charts, CSV files, where ants walked, and pictures |
| `menu`, `window` | Home screen, pause and full screen |

For example, the button that restarts a run writes `SimCommand::Reset`. It does not know who answers.

## `forage_bench`: the validation

Each file of [`experiments/`](../experiments) describes a published experiment: the map, the number of
runs, and the result to compare with. The bench replays them with the same rules and the same
configuration as the application, and writes [validation.md](validation.md).

Those whose name starts with `exam` were never used to adjust a parameter.

## Where to start

| To change | Look at |
|---|---|
| A number | [`config/default.toml`](../config/default.toml) |
| How ants behave | `crates/forage_core/src/behavior.rs` |
| What is drawn | `crates/forage_viz/src/scene/` |
| The interface | `crates/forage_viz/src/ui/` |
| A map or an experiment | [`maps/`](../maps), [`experiments/`](../experiments) |
