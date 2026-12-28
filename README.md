<p align="center">
  <img src="assets/icon/icon.png" width="112" alt="An ant on its trail, on a card bridge">
</p>

<h1 align="center">AntColony</h1>

<p align="center">
  A simulation of the black garden ant, <em>Lasius niger</em>, looking for food.<br>
  Its rules come from published experiments, and are tested against them.
</p>

<p align="center">
  <a href="https://github.com/Jul1111/AntColony/actions/workflows/ci.yml"><img src="https://github.com/Jul1111/AntColony/actions/workflows/ci.yml/badge.svg" alt="State of the checks"></a>
  <a href="https://github.com/Jul1111/AntColony/releases"><img src="https://img.shields.io/github/v/release/Jul1111/AntColony?color=e2582d" alt="Latest version"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT license"></a>
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="#what-you-can-do">What you can do</a> ·
  <a href="#the-science">The science</a> ·
  <a href="#does-it-behave-like-real-ants">Validation</a> ·
  <a href="#how-it-is-built">Code</a>
</p>

![A trail forming between the nest and the food in twenty simulated minutes](docs/images/trail.gif)

<p align="center"><em>Twenty minutes in the life of a colony. Nobody tells the ants
which branch is shorter.</em></p>

## Quick start

### Download

Get the application for macOS or Windows from the
[releases](https://github.com/Jul1111/AntColony/releases), unzip it and open it. It is not signed, so
the system warns the first time:

- **macOS** (11 or later): try to open it, then **System Settings → Privacy & Security → Open Anyway**.
- **Windows:** **More info → Run anyway**.

Your maps, pictures and exports are in the folder opened by **Settings → Map → Files**.

### Or build it

You need [Rust](https://rustup.rs) 1.97 or later. On Linux, also install the
[libraries that Bevy needs](https://github.com/bevyengine/bevy/blob/main/docs/linux_dependencies.md).

```sh
git clone https://github.com/Jul1111/AntColony.git
cd AntColony
cargo run --release -p forage_viz
```

The first build takes a few minutes. Press **Play**, then `F1` for the list of controls.

## What you can do

**Follow one ant.** Pick it with a click: the view stays on it, the others fade, and a card shows what it
feels: the trail under each antenna, the food in its crop, and where it believes the nest is.

![The view follows an ant from the nest to the food](docs/images/follow.gif)

| | |
|---|---|
| ![Home screen](docs/images/home.png) | ![Card bridge by day](docs/images/day.png) |
| **Start from home**, with the colony already at work. | **Switch between day and night** in one click. |
| ![Maze](docs/images/maze.png) | ![Rich and poor food sources](docs/images/two_sources.png) |
| **Try the maps:** double bridge, detour, garden, maze, open field, rooms, two sources. | **Compare foods:** ants mark the way to rich food more, and often refuse poor food. |

**Read the colony:** food, workers, births and deaths, with charts of the whole run and a CSV export.

![Statistics beside the map](docs/images/stats.png)

**Replay real experiments:** fourteen of them, published by biologists. A card counts the ants of your run
beside the result obtained with real ones.

![A bridge with a short and a long branch, and the published result](docs/images/experiment.png)

**Watch a colony adapt:** in the rooms, ants empty the small source next door, then turn to the large one far away.

![Six rooms with narrow doors, and trails to two food sources](docs/images/rooms.png)

You can also:

- **see where ants walked** since the start, instead of the trail (`G`);
- **draw your own world** with the mouse: walls, food and nest, with undo and redo;
- **change the rules while it runs:** speed, memory, trails, contacts, hunger, temperature, births and deaths;
- **go up to 120 times** faster than real life;
- **save a picture** of the scene without the interface (`F12`);
- **save** maps and palettes, and find your settings again at the next start.

## The science

### The question

An ant sees a few centimetres around it and knows nothing of the map. Yet a colony finds the short way to its
food, and keeps to it. No ant decides this. It *emerges* from many ants following simple rules, and this is
called **self-organisation**.

### How a trail chooses the short way

1. An ant finds food by chance, drinks, and goes home. On its way, it lays drops of a scented
   substance, a **pheromone**.
2. Other ants smell it and tend to follow it. When they find food, they mark the way too.
3. On a short way, ants come back sooner, so marks add up faster. The stronger trail attracts more ants, which
   make it stronger still. This is a **positive feedback**.
4. The pheromone evaporates. Ways that nobody uses fade away.

Two formulas are at the heart of it. When an ant compares the trail on its left, $L$, and on its right, $R$, it
goes left with a probability of

```math
P_\text{left} = \frac{(k + L)^2}{(k + L)^2 + (k + R)^2}
```

The square matters: a slightly stronger trail attracts *much* more than its share, so the colony ends up
choosing one side. The constant $k$ makes ants hesitate when both trails are faint. The form comes from
[Dussutour et al., 2004](https://arxiv.org/pdf/cond-mat/0403142); in the simulation, it sets how sharply an ant
turns toward the stronger side. And without new marks, a trail of level $C_0$ fades with time $t$, at the pace
measured by Beckers et al. in 1993:

```math
C(t) = C_0 \, e^{-t/\tau} \qquad \tau = 47\ \text{min}
```

### An ant is more than a trail follower

Pheromones alone do not explain what real ants do. Each rule below was added because an experiment calls for it.

| Behaviour | What the simulation does | Source |
|---|---|---|
| **Sense of place** | An ant adds up its own steps to know where the nest is, with errors that grow on the way. | [Workers use path integration](https://pmc.ncbi.nlm.nih.gov/articles/PMC3291321) |
| **Memory** | It remembers the way to its food on 75 % of trips after one visit, 95 % after three. | [Grüter 2011](https://link.springer.com/article/10.1007/s00265-010-1020-2) ¹ |
| **Independence** | 13 % of the time, it ignores the trail and explores. | [2026 study](https://epub.uni-regensburg.de/79499/1/s00040-026-01106-9.pdf) |
| **Refusal** | It tastes food, and often walks on if it is poorer than what its colony has in store. | [2026 study](https://d-nb.info/1397739622/34) ⁴ |
| **Taste** | It lays 43 % more marks for rich food than for poor food. | [Beckers 1993](https://www.doi.org/10.1007/BF01240531) ¹ |
| **Marks that vary** | It marks most beside the food, more when the food is far, and less on strong trails. | [Czaczkes 2024](https://epub.uni-regensburg.de/59034/1/s00040-024-00995-y.pdf) |
| **Contacts** | Two ants that meet head-on lose about 0.45 s, and crowded ants lay fewer marks. | [Dussutour 2005](https://journals.biologists.com/jeb/article/208/15/2903/15758/Temporal-organization-of-bi-directional-traffic-in) ¹, [Czaczkes 2013](https://www.socialinsect-research.com/resources/Publications/Czaczkesetal.2013b.pdf) |
| **Pushing** | At the entry of a narrow branch, an ant is pushed to the other branch in 57 % of encounters. | [Dussutour 2004](https://arxiv.org/pdf/cond-mat/0403142) |
| **Hunger** | A colony is full with two loads per worker, and full colonies send fewer ants. | [Mailleux 2006](https://journals.biologists.com/jeb/article/209/21/4224/16321/Starvation-drives-a-threshold-triggering), [Greenwald](https://arxiv.org/html/2107.11075v1) ² |
| **Births and deaths** | Workers live one to two years; a fed queen lays more eggs. | [AnAge](https://genomics.senescence.info/species/entry.php?species=Lasius_niger) ³ |

<sub>¹ Known from a summary or an abstract, not from the full text. ² Measured on another species. ³ Only the
length of life: the number of eggs and the risk outside are assumptions. ⁴ The share of ants that refuse is
measured; how the food in store changes it is an assumption.</sub>

Temperature also changes how fast ants walk and how many go out, and distances are in millimetres and times in
seconds, so that results can be compared with real ones.

### Does it behave like real ants?

A pretty trail proves nothing. A second program replays published experiments, without a window, and compares the
results:

| | Agrees |
|---|---|
| Published results reproduced | **9 of 12** |
| Results kept apart as an exam, never used to choose settings | **3 of 3** |

A few of them:

| Experiment | Real ants | Simulation |
|---|---|---|
| Short and long branch | A large majority on the short one | 12 of 12 runs ✅ |
| Two equal branches, 10 mm wide | Most runs choose one branch | 11 of 12 runs ✅ |
| Two equal branches, 6 mm wide | Most runs use both | 10 of 12 runs ✅ |
| Poor food, then rich food added later | They stay on the poor one | 40 of 40 runs ✅ |
| Rich and poor food together | Always the rich one | 34 of 40 runs ❌ |

Every result, run by run, is in [`docs/validation.md`](docs/validation.md).

### What it does not do

- **Rich food does not always win** against poor food, as it does with real ants: about 9 runs in 10.
- Some values are **assumptions**, chosen by hand or fitted to the experiments. They are marked as such in
  [`config/default.toml`](config/default.toml).
- All food is sugar, there is no winter, and the inside of the nest is not simulated.
- It is a tool to explore and understand, not a peer-reviewed model.

The full story, with the reasons, the limits and the alternatives of every choice, is in
[`docs/decisions.md`](docs/decisions.md).

## How it is built

| Crate | Role |
|---|---|
| [`forage_core`](crates/forage_core) | The simulation: world, ants, pheromones. No graphics; on one system, the same seed always gives the same run. |
| [`forage_viz`](crates/forage_viz) | The application, made of independent [Bevy](https://bevyengine.org) plugins, with [egui](https://www.egui.rs) for the interface. |
| [`forage_bench`](crates/forage_bench) | Replays the experiments of [`experiments/`](experiments) and writes the report. |

| Document | What you find in it |
|---|---|
| [Architecture](docs/architecture.md) | How the code is organised, and where to start |
| [Decisions](docs/decisions.md) | Every choice, with its reasons, its limits and the alternatives |
| [Validation](docs/validation.md) | The experiments replayed, compared with the published results |

### Settings

Nothing is hardcoded: behaviour, colors, keys and sizes are in [`config/default.toml`](config/default.toml). Your
own file only needs the values it changes:

```sh
cargo run --release -p forage_viz -- --config my.toml
```

Maps are TOML files too: see [`maps/`](maps). Those you save appear in the list of maps.

### Replaying the experiments

The application replays one run at a time. This makes all of them, and writes the report:

```sh
cargo run --release -p forage_bench                              # all of them, several minutes
cargo run --release -p forage_bench -- --only bridge --runs 4    # a quick look
cargo run --release -p forage_bench -- --report docs/validation.md
```

### Checks

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

### Making the applications

`./packaging/macos.sh` makes `dist/AntColony.app`, and `./packaging/windows.ps1` makes `dist/AntColony` with
`AntColony.exe`. GitHub builds both for each version.

## Contributing

Bug reports and sources about ants are as welcome as code: see [CONTRIBUTING.md](CONTRIBUTING.md). What changed
in each version is in [CHANGELOG.md](CHANGELOG.md).

Please be kind: the project follows a [code of conduct](CODE_OF_CONDUCT.md). Security problems have their
[own way](SECURITY.md) to be reported.

## Citing

If AntColony helps your work, use **Cite this repository** on the right of this page, and cite the articles
that its rules come from.

## Credits

- [Instrument Sans](https://github.com/Instrument/instrument-sans) font, under the
  [Open Font License](assets/fonts/OFL.txt), and [Phosphor](https://phosphoricons.com) icons (MIT).
- The researchers cited above, who watched thousands of ants so that this could be checked.

## License

[MIT](LICENSE). The font keeps its own license, the [Open Font License](assets/fonts/OFL.txt).
