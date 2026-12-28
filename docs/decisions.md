# Architecture decisions

Durable log of accepted architectural choices. Each entry records what was decided,
why, and which alternatives were set aside. Entries are append-only: a decision that
changes gets a new entry that supersedes the old one (mark the old one `Superseded by D-xx`).

Format: `D-<number> — <title>` · date · status.

---

## D-01 — Rust + Bevy for the application
2026-12-25 · Accepted

- **Decision:** the visualizer is written in Rust with the Bevy engine.
- **Why:** native performance for animating many ants and edges; ECS fits a
  simulation made of many independent entities.
- **Alternatives:** egui/eframe (lighter, less suited to a rich animated scene),
  Iced (Elm architecture, more work for an animated canvas).

## D-02 — Cargo workspace with two crates
2026-12-25 · Superseded by D-20

- **Decision:** `crates/aco_core` holds the pure algorithm (no GUI dependency, deterministic
  for a given seed); `crates/aco_viz` holds the Bevy application. Each crate has its own
  `src/` and `tests/`.
- **Why:** the algorithm stays testable and reusable without a window; the compiler
  enforces that the core never depends on Bevy; another front end could be added later.
- **Alternatives:** a single crate with modules (boundary by convention only); three crates
  with a separate config crate (not needed yet).

## D-03 — Configuration in TOML, no hardcoded values
2026-12-25 · Accepted

- **Decision:** every value (algorithm parameters, city generation, render sizes, theme
  colors, window, speed, key bindings, slider bounds) lives in `config/default.toml`,
  embedded in the binary and overridable with `--config <path>` or `ACO_CONFIG`.
  One file, one section per domain: `window`, `instance`, `colony`, `simulation`, `render`,
  `ui`, `theme`, `keys`. Unknown keys are rejected.
- **Why:** the application must be evolvable; TOML is the Rust ecosystem standard.
- **Alternatives:** RON (closer to Rust types), YAML (fragile indentation), several files.

## D-04 — Problem scope: symmetric Euclidean TSP
2026-12-25 · Superseded by D-20

- **Decision:** the colony solves the travelling salesman problem only, as in the
  reference article. No generic `Problem` abstraction for now.
- **Why:** YAGNI; a trait can be extracted when a second problem appears.

## D-05 — Variants: Ant Colony System and MAX-MIN Ant System
2026-12-25 · Superseded by D-20

- **Decision:** implement ACS (Dorigo & Gambardella, 1997) and MMAS (Stützle & Hoos, 2000).
- **Alternatives:** Ant System, Elitist Ant System (not selected for the first version).

## D-06 — One `AcoVariant` trait with three hooks
2026-12-25 · Superseded by D-20

- **Decision:** variants implement `choose_next` (transition rule), `local_update` (after each
  move, used by ACS) and `global_update` (end of iteration). A tagged config enum
  (`kind = "acs" | "max_min"`) builds the variant.
- **Why:** adding a variant = one struct + one enum entry.
- **Alternatives:** two composable traits (`TransitionRule` + `PheromoneUpdate`), more
  flexible but more abstract.

## D-07 — Step-by-step simulation
2026-12-25 · Superseded by D-20

- **Decision:** the core exposes `step()` (every ant moves one city) and `iterate()`
  (steps until every tour is closed).
- **Why:** the GUI can show ants moving and ACS local updates in real time.
- **Alternatives:** compute whole iterations and replay them (hides local updates).

## D-08 — Git workflow
2026-12-25 · Accepted

- **Decision:** private repository; one feature = one `feat/<name>` branch = one pull request;
  Claude opens PRs, the owner reviews and merges; Claude never merges. Every design step is
  validated by the owner before code is written.

## D-09 — Five Bevy plugins communicating through messages
2026-12-25 · Accepted

- **Decision:** `ConfigPlugin`, `SimulationPlugin`, `RenderPlugin`, `UiPlugin`, `InputPlugin`.
  They share data only through resources and messages (`SimCommand` in, `SimEvent` out),
  never through direct calls.
- **Why:** each plugin can be replaced, disabled or tested alone.

## D-10 — UI with bevy_egui, chart with egui_plot
2026-12-25 · Accepted

- **Decision:** the control panel uses `bevy_egui`; the convergence chart uses `egui_plot`.
  UI text is in English.
- **Alternatives:** native `bevy_ui` (much more code for sliders and charts), Bevy Feathers
  (experimental), hand-drawn chart (no axes or hover).

## D-11 — Scene rendered with meshes and materials
2026-12-25 · Superseded by D-20

- **Decision:** cities and ants are entities with meshes and materials; pheromone edges and the
  best tour are each one dynamic mesh rebuilt when the colony changes (one draw call).
- **Why:** smooth anti-aliased shapes, per-element color/alpha, scales to hundreds of cities.
- **Alternatives:** gizmos (debug look, global line width); one entity per edge
  (thousands of entities and materials).

## D-12 — Simulation clock and phases
2026-12-25 · Superseded by D-20

- **Decision:** an accumulator turns `steps_per_second` into whole steps per frame (capped by
  `max_steps_per_frame`); the remaining fraction animates ants. Phases: `Paused`, `Running`,
  `Finished` (`max_iterations` reached).
- **Why:** speed independent of frame rate; a high speed cannot freeze the app.
- **Alternatives:** running the colony on a background thread (more complex, only useful for
  very large instances).

## D-13 — World-to-screen transform
2026-12-25 · Superseded by D-20

- **Decision:** a `SceneTransform` resource maps world coordinates to pixels, fitting the
  instance beside the UI panel; render sizes in config are in pixels.
- **Alternatives:** a camera framing world units (ready for zoom/pan, but sizes must be
  converted at every zoom level).

## D-14 — Ant animation
2026-12-25 · Superseded by D-20

- **Decision:** ants interpolate linearly along their last move and fade in/out around
  iteration changes (`render.ant_fade`).

## D-15 — Visual style and layout
2026-12-25 · Partially superseded by D-20 (dark theme kept; panel sections were TSP-specific)

- **Decision:** dark minimal theme by default; side panel with four collapsible sections
  (Controls, Stats, Parameters, Convergence).

## D-16 — Variant presets and live parameter edits
2026-12-25 · Superseded by D-20

- **Decision:** `[colony].variant` selects the active variant; `[variants.acs]` and
  `[variants.max_min]` hold the values used whenever a variant is selected, and session
  edits are remembered per variant. Slider edits are sent when the slider is released.
- **Alternatives:** remembering only the last typed value; sending on every drag frame;
  an Apply button.

## D-17 — Pull request breakdown for the first version
2026-12-25 · Superseded by D-20

- **Decision:** `feat/core`, then three stacked PRs for the application:
  (1) skeleton + `ConfigPlugin` + TOML, (2) simulation + rendering, (3) UI + input.

## D-18 — Architecture decision log
2026-12-25 · Accepted

- **Decision:** accepted architectural choices are recorded in `docs/decisions.md`; the pull
  request implementing a new decision appends its entry.

## D-19 — City layouts selectable in the UI
2026-12-25 · Superseded by D-20

- **Decision:** `[instance].layout` selects the active layout (`uniform`, `circle`, `clusters`);
  `[layouts.*]` hold the values used whenever a layout is selected, and session edits are
  remembered per layout (same pattern as D-16). A **Cities** panel section edits the layout
  and its counts (city count, or clusters / cities per cluster / spread); a committed edit
  sends `SimCommand::SetLayout`, which generates new cities and restarts the colony.
  World sizes (width, height, radius) stay config-only, since the scene is fitted to the window.
  The `explicit` layout (fixed list of cities) is removed.
- **Why:** choose the number of cities without editing the config file.
- **Alternatives:** a single "cities" slider on the active layout only; applying the change
  only on "New cities"; keeping `explicit` as an optional config-only layout.

## D-20 — Pivot from the travelling salesman problem to foraging
2026-12-25 · Accepted

- **Decision:** the project now simulates **ant colony foraging** (free ants in 2D between a
  nest and food sources) and the travelling salesman visualization is removed entirely.
  Crates: `crates/forage_core` (pure simulation, no GUI dependency) and `crates/forage_viz`
  (Bevy application). The removal keeps the reusable base: config loading (TOML, D-03),
  theme, window, `InputPlugin` (`KeyboardCaptured`), themed egui side panel, plugin
  architecture (D-09), and this log.
- **Why:** foraging shows the behaviour the algorithm comes from (trails emerging from
  pheromones), and ants actually find their own paths instead of hopping along graph edges.
- **Alternatives:** keeping both as two modes; two separate applications; removing the
  travelling salesman only once foraging is playable.
- **Supersedes:** D-02 (crate names), D-04, D-05, D-06, D-07, D-11, D-12, D-13, D-14, D-16,
  D-17, D-19, and the panel sections of D-15.

## D-21 — Foraging model
2026-12-25 · Accepted (to be implemented)

- **World:** continuous ant positions; a grid (configurable cell size) stores pheromones and walls.
- **Pheromones:** two fields. Searching ants lay *home* pheromone and follow *food*
  pheromone; carrying ants lay *food* pheromone and follow *home* pheromone. The deposit
  decreases with the time since the ant last left the nest or a food source, so the
  gradient favours the shortest paths. Fields evaporate (optional diffusion).
- **Movement:** continuous heading; three sensors (left, front, right) sample the target
  field, the ant turns toward the strongest, plus random wander; walls deflect ants.
- **Environment (first version):** nest and finite food sources (counted when brought
  home), walls/obstacles, mouse editing, predefined maps (double bridge, maze, open field).
- **Scale:** up to ~5,000 ants, simulated on the CPU; pheromone grid rendered as a texture.
- **Alternatives:** a single food field plus a nest compass (path integration); grid-cell
  movement; GPU compute simulation.

## D-22 — Non-additive pheromone marks and short-range perception
2026-12-25 · Accepted

- **Decision:** an ant raises its cell to `max(current, level)` instead of adding to it, with
  `level = deposit × e^(−t / decay_time)` (D-21). An ant within `sensor_distance` of its
  target (the nest for carrying and homing ants, the nearest food source for searching
  ants) steers straight toward it. A blocked move turns the ant back with a random
  spread of `bounce_spread_deg`.
- **Why:** with additive deposits the field peaks where traffic is densest, not at the nest:
  in a test run, carrying ants circled 70 units from the nest and delivered nothing in
  5 minutes. With marks, a fresher trace (closer to its source) always wins, so the field
  increases toward the source; perception gets ants through the last few units.
  Measured on the double bridge with 2,000 ants: all food delivered, and the short route
  carries far more food pheromone than the long one (423 vs 8 after 30 s).
- **Alternatives:** marks without perception; additive deposits plus a nest that emits
  home pheromone continuously (busy trails stay attractors).

## D-23 — Simulation clock and scene rendering for foraging
2026-12-25 · Accepted

- **Decision:**
  - The simulation is a `Sim` resource stepped in `FixedUpdate` at
    `[simulation] ticks_per_second`; pause and speed go through `Time<Virtual>`.
  - The scene is placed in world units (origin bottom-left, y up). A `Camera2d` is scaled
    and offset every frame to frame the world in the area left by the panel, with
    `[render] margin`.
  - Both pheromone fields are blended into one grid texture (hue mixes the two colors in
    proportion, opacity follows the stronger field); `PheromoneLayers` selects which fields
    are drawn. Walls are a second, static texture.
  - The nest and food sources are disc meshes; a source fades toward
    `empty_food_opacity` as it empties.
  - All ants are one mesh of vertex-colored triangles rebuilt every frame
    (`NoFrustumCulling`, since its bounds change).
  - Maps are chosen with `[simulation] map`: a bundled name or a path to a `.toml` file.
    Map or parameter errors stop the startup with a message.
- **Why:** Bevy already provides a fixed timestep with catch-up and a pausable virtual
  clock; a camera in world units gives screen-to-world conversion for free (mouse editing
  in PR 4); one texture and one mesh keep 5,000 ants and two fields to a few draw calls.
- **Alternatives:** a custom tick accumulator; a world-to-pixel transform (D-13); one
  sprite per ant; one texture per field.

## D-24 — Control panel, commands and statistics
2026-12-25 · Accepted

- **Decision:**
  - Other plugins change the simulation only by sending `SimCommand` messages
    (`TogglePause`, `Step`, `Reset`, `NewSeed`, `SetSpeed`, `SetParams`). The
    `SimulationPlugin` is the only writer of `Sim` and `Time<Virtual>`.
  - The panel has:
    - play/pause, step (only while paused), reset with the same seed, and new seed;
    - a logarithmic speed slider and checkboxes for the pheromone layers;
    - one slider per `[ants]` / `[pheromones]` parameter, applied live, plus a
      "Defaults" button that restores the configuration values;
    - counters and two `egui_plot` charts: delivery rate and carrying ants.
  - Slider bounds come from `[ui.sliders]`, shortcuts from `[keys]` (Bevy `KeyCode` names,
    through Bevy's `serialize` feature), and chart sampling from `[stats]`.
  - A separate `StatsPlugin` samples `StatsHistory`; the history restarts when the
    simulated time goes backwards (reset), so it needs no reset message.
- **Why:** a single writer keeps the clock and the simulation consistent and testable
  headless; the UI stays a pure view that sends requests.
- **Alternatives:** the panel mutating `Sim` and `Time<Virtual>` directly (tighter coupling);
  no chart, or a single cumulative curve.

## D-25 — Mouse editing of the world
2026-12-25 · Accepted

- **Decision:**
  - The core gains an `Edit` type: paint or erase walls, add or remove food, move the
    nest, erase pheromones. `Simulation::apply` applies an edit to the running world
    and to a **base world**. `reset()` restarts from the base, so edits survive a reset;
    `revert_map()` rebuilds the base from the original map.
  - The nest and food sources are protected from walls; nest or food inside a wall is
    rejected. New wall cells lose their pheromone, and ants caught in them move to the
    nearest free cell (breadth-first search).
  - `walls_revision()` changes with the walls, so the wall texture is redrawn only then.
  - In the app, an `EditorPlugin` turns mouse presses into `SimCommand::Edit`:
    - brushes (walls, pheromone eraser) stamp every half radius along a drag;
    - food and nest act once per press;
    - the panel sets `PointerCaptured` while the pointer is over it;
    - a gizmo circle previews the brush.
  - The panel's "Edit" section selects the tool and its sizes, and offers "Revert map".
    Initial values come from `[editor]`, slider bounds from `[ui.sliders]`.
- **Why:** editing through commands keeps the simulation plugin the only writer (D-24);
  a base world lets a hand-drawn map be replayed with several seeds.
- **Alternatives:** reset dropping every edit; removing ants caught in walls;
  camera zoom and pan (left for later).

## D-26 — Map selection, saving and empty maps
2026-12-25 · Accepted

- **Decision:**
  - The panel lists the bundled maps, then the `.toml` files of `[maps] directory`, with a
    "Refresh" button. A file named like a bundled map is listed once, as the bundled map.
  - "New empty" starts a map of `[maps.empty]` size with only the nest in the middle.
  - "Save as" writes the edited map to the maps directory. It never overwrites a file and
    refuses bundled names.
  - Painted walls are saved as a new wall kind, `cells`: run lengths alternating free and
    wall cells, top row first. Food sources are saved full.
  - A `MapsPlugin` does all the file access and reports the outcome in `MapStatus`. It
    replaces the map through `SimCommand::LoadMap`; the simulation keeps the current
    parameters and restarts with the configured seed, or a random one.
  - The `MapChanged` message makes the scene rebuild its textures and nest; the camera,
    food discs and statistics adapt by themselves.
- **Why:** file access stays out of the simulation and the UI; `cells` stores any painted
  shape exactly, in plain TOML; never overwriting protects the bundled and user maps.
- **Alternatives:** a native file dialog (extra dependency); exporting walls as shapes
  (lossy for painted cells); resetting parameters on each map change.

## D-27 — Glow look, palettes and world rendering
2026-12-25 · Accepted

- **Decision:**
  - The scene uses a "sci-fi glow" look on a grey background, chosen from animated
    mock-ups (organic vs. neon, then glow palettes on grey).
  - `[theme]` keeps only the interface colors (`panel`, `text`, `accent`, `error`), plus:
    - `palette`: the scene palette used at startup;
    - `background_grey` (0 to 100) and `glow` (0 to 1);
    - `[[theme.palettes]]`: named sets of colors (`home`, `food`, `walls`, `nest`,
      `ants`, `accent`, `tint`). Ten palettes ship by default.
  - The background takes its hue from the palette's `tint` and its lightness from
    `background_grey`, from 12 % to 34 %. A faint grid sits under the world.
  - Walls are drawn from a signed distance field computed on the wall grid (chamfer
    distance), sampled bilinearly into a texture of `[render] wall_pixels_per_cell`. It
    gives a glowing rim, a soft halo outside, and topographic lines inside. It works for
    any wall, painted ones included, and is redrawn when the walls or the palette change.
  - Food sources and the nest form one vertex-colored mesh, rebuilt every frame on real
    time, so the animations keep moving while the simulation is paused:
    - food: a honeycomb of pulsing crystals on a halo. Outer crystals vanish first as the
      source empties, and a ring shows the amount left;
    - nest: expanding rings, a rotating dashed circle and a hexagonal core.
  - The scene owns an `ActivePalette` resource. The panel's "Look" section changes the
    palette, the grey and the glow; textures and the clear color follow.
  - New `[render]` keys: `home_trail_opacity`, `grid_spacing`, `wall_rim_width`,
    `wall_glow_width`, `wall_contour_spacing`, `wall_pixels_per_cell`,
    `food_crystal_size`, `pulse_speed`, `nest_ring_period`.
    `empty_food_opacity` is removed.
- **Why:** a distance field gives the same look to every wall, whatever its source.
  Palettes in TOML make the look customizable without code. One mesh per frame keeps
  animated markers cheap, the same way ants are drawn.
- **Alternatives:**
  - a dedicated drawing per map shape (painted walls would look different);
  - gizmo lines (no fill or halo);
  - a custom shader (deferred to the bloom PR).
- **Next:** ant sprites, camera and bloom, game HUD with a palette editor, menus, polish.

## D-28 — Generated animated ant sprites
2026-12-25 · Accepted

- **Decision:**
  - The ant sprites are drawn by code, so the app ships no image file.
    - The atlas has 6 frames of a tripod-gait walk cycle, in two rows: a plain ant, and an
      ant carrying a crumb.
    - Each sprite has legs, antennae, an abdomen, a thorax and a head, built from
      anti-aliased capsules and ellipses.
  - The atlas uses the palette colors: `ants` for the body and `food` for the crumb. A
    halo scaled by `glow` is baked in. The atlas is redrawn when the palette changes.
  - Mipmaps (box filter weighted by alpha, down to 4 px per frame) and a trilinear sampler
    keep legs from shimmering when ants are small on screen.
  - All ants stay one mesh rebuilt every frame (D-23), now made of textured quads.
    - Vertex colors only carry the opacity: ants walking home empty-handed are drawn at
      `homing_opacity`.
  - The walk frame follows simulation time, ant speed and `[render] ant_stride`, plus a
    per-ant offset (golden ratio of its index). Ants freeze when paused and do not march
    in step.
  - `[render]`: `ant_length` stays the body length. `ant_width` is removed (the sprite
    sets the proportions). New keys: `ant_sprite_pixels` (a power of two, at least 16),
    `ant_stride`, `homing_opacity`.
- **Why:**
  - Generating the atlas keeps every color tied to the palette and needs no assets.
  - A single mesh keeps 2000 ants cheap and avoids syncing one entity per ant.
- **Alternatives:**
  - one Bevy `Sprite` entity per ant;
  - tinting by state instead of a crumb;
  - larger ants (detail will come from the camera zoom).

## D-29 — Camera zoom and pan, bloom and vignette
2026-12-25 · Accepted

- **Decision:**
  - A `ViewPlugin` owns two resources:
    - `CameraView`: zoom and centre, current and target;
    - `ViewDrag`: the drag state.
  - The scene's camera turns the view into a transform with `frame_view`, the zoomed
    form of `fit_world`.
  - Controls:
    - the wheel or a trackpad pinch zooms toward the cursor;
    - a middle drag, or the `[keys] pan` key held with a left drag, moves the view;
    - `[keys] fit_view` frames the whole map again, and so does a new map.
  - Zoom stays within `[camera] min_zoom..max_zoom`, and the view eases toward its target
    at `smoothing` per second. The centre is clamped so the view stays inside the map.
  - The panel blocks zooming while the pointer is over it. While the pan key is held or
    the view is dragged, the editor does not paint.
  - When the pan key is also the pause key (Space by default), pause toggles on release,
    and only if the view was not moved meanwhile.
  - The camera uses Bevy's native `Bloom` (additive, with a threshold) and `Vignette`,
    with `Tonemapping::None` so palette colors are unchanged.
    - Bloom strength is `bloom_intensity × glow`.
    - While bloom is on, the halos drawn into textures are scaled by
      `baked_glow_with_bloom` so the two do not add up.
    - "Effects" in the panel's Look section switches bloom and the vignette off.
  - New `[camera]` section; new keys `[keys] pan` and `fit_view`; new `[render]` keys
    `effects`, `bloom_intensity`, `bloom_threshold`, `baked_glow_with_bloom`,
    `vignette_intensity`, `vignette_radius`.
- **Why:** the left button stays with the editor. Native post-processing needs no
  shader. Easing makes zoom feel smooth.
- **Alternatives:**
  - right drag to pan (the eraser would move);
  - keyboard panning;
  - a separate pause key;
  - a custom post-process shader.

## D-30 — Game HUD, fonts, icons and palette editor
2026-12-26 · Accepted

- **Decision:**
  - The side panel is replaced by a HUD floating over the map, which now uses the whole
    window (`[render] margin` leaves room for the bars):
    - top bar: play / pause, step, `[ui] speed_presets`, food, ants and time counters,
      and the drawer button;
    - bottom tool bar: editing tools and the settings of the selected one;
    - right drawer, closed at startup, with Stats, Parameters, Map and Look pages. It
      slides over the map without reframing it. `[keys] drawer` (Tab) toggles it;
    - toasts in the bottom-left corner.
  - Any plugin reports an outcome with a `Notification` message; the HUD shows it for
    `[ui] toast_duration`. It replaces `MapStatus` and the log warnings about rejected
    commands. A repeated notification is shown once.
  - Text uses Inter (OFL, embedded from `assets/fonts`), icons use Phosphor (MIT, from the
    `egui-phosphor` crate).
  - The interface accent and the brush preview follow the palette's `accent`.
    `[theme] accent` is removed.
  - The Look page edits the seven palette colors live. "Save" writes the palette to
    `[theme] user_palettes`, in the `[[theme.palettes]]` format of the configuration.
    - Built-in palettes are never modified, and their names are refused.
    - A `PalettesPlugin` does the file access. A file that cannot be parsed is reported
      and never overwritten.
    - "Copy TOML" copies the palette as a block to paste in a configuration file.
  - Only text fields capture the keyboard, so buttons never react to Space or Tab.
  - `[ui] panel_side` and `panel_width` are removed. New keys: `hud_margin`,
    `drawer_width`, `animation_time`, `toast_duration`, `speed_presets`; new `[ui.style]`
    keys: `panel_radius`, `panel_opacity`, `text_size`, `small_size`, `heading_size`,
    `icon_size`.
- **Why:** the map gets the space, and the frequent actions stay one click away.
  Notifications keep file and simulation plugins independent from the HUD.
- **Alternatives:**
  - drawer open at startup, with the map reframed next to it;
  - Space Grotesk with Lucide icons, or JetBrains Mono everywhere;
  - palettes kept for the session only.

## D-31 — Home screen, pause menu and unsaved edits
2026-12-26 · Accepted

- **Decision:**
  - The application starts on a home screen (Play, Maps, Look, Quit). The configured map
    runs for real behind a dark veil, with the HUD hidden. Play restarts it from zero.
    `[ui.menu] show_home = false` starts directly in the simulation.
  - `[keys] menu` (Escape), or the top bar's menu button, opens the pause menu: Resume,
    Restart, Maps, Look, Main menu, Quit. The simulation is frozen meanwhile, and Resume
    gives back the previous state (paused or running). Space stays a plain pause, so a
    paused map can still be edited and stepped. In the menus, the key goes back one level.
  - The Maps page shows one tile per map of the catalog, with a preview drawn from its
    file in the palette's colors, and a "New empty" tile. A click plays the map. A file
    that cannot be read is shown as such and leaves the menu open.
  - The Look page is the one of the drawer, shown on the side without veil.
  - Leaving an edited map (home screen, other map, quit) asks to save, discard or cancel.
    The map list of the drawer asks too. Closing the window does not.
  - `forage_core` tracks unsaved edits of walls, food and nest (`has_unsaved_edits`,
    `mark_saved`). Erased pheromones do not count.
  - A `MenuPlugin` owns the `Menu` state and handles `MenuRequest` messages; the UI only
    draws it. `MapRequest::Load` names the map's source instead of its index, which
    changes when a map is saved.
  - New `[ui.menu]` section and `[keys] menu`.
- **Why:** keeping the menu logic out of egui makes it testable without a window. A live
  colony shows what the application does before any click.
- **Alternatives:**
  - a still background, or no home screen by default;
  - a plain list of map names;
  - opening the menu on every pause (no more editing or stepping while paused);
  - losing the edits without a warning.

## D-32 — Finishing touches: undo, controls, settings, partial configuration
2026-12-26 · Accepted

- **Decision:**
  - **Undo / redo** of walls, food and nest, with Cmd or Ctrl + `[keys] undo`, Shift to
    redo, and two buttons of the tool bar. One brush stroke is one step.
    - `forage_core` keeps up to `[editor] undo_steps` earlier versions of the edited map.
      Restoring one does not restart the simulation, and gives back no food already eaten.
    - `undo` is the character typed, not a key position, so it works on every keyboard
      layout (the key at the `KeyZ` position types "w" on an AZERTY keyboard).
    - A map brought back to its saved state no longer counts as edited.
  - **Editing:** keys 1 to 4 select the tools; the wheel resizes the brush while
    `[keys] brush_size` (Shift) is held. The brush preview is a translucent disc in the
    color of the tool, and red when it erases or cannot be used there.
  - **Controls page** (F1, or the menus), written from `[keys]`. Every parameter slider
    has a tooltip.
  - **Full screen** with F11 or the menus; `[window] fullscreen` sets the start state.
  - **Small windows:** `[window] min_width` and `min_height`; the bars, the drawer, the
    toasts and the menu pages adapt instead of overlapping.
  - **Partial configuration files:** a `--config` file holds only the values it changes;
    the others come from `config/default.toml`. Unknown keys stay errors. Its palettes are
    added to the built-in ones, or replace those of the same name.
  - **Remembered settings:** palette, background, glow, effects, speed, tool and brush
    size are kept in `[settings] file`, and take precedence over the configuration.
    - Only what differs from the configuration is written.
    - The file is written shortly after a change and at exit, since some ways of quitting
      stop the application at once.
    - A file that cannot be parsed is reported and left untouched. "Reset settings", in
      the Look page, goes back to the configuration.
- **Why:** a configuration that must be complete broke at every new key. Snapshots of the
  map are simpler than inverse edits, and small (one wall grid per step).
- **Alternatives:** storing inverse edits; including pheromones in undo; writing every
  setting (later configuration changes would be hidden).

## D-33 — Real units and faster time
2026-12-26 · Accepted

- **Decision:**
  - The target species is the black garden ant, *Lasius niger*. This is the first of the
    steps that bring the simulation closer to real ants.
  - **One world unit is one millimetre.** Maps are unchanged: the double bridge is
    80 × 50 cm, the size of a laboratory setup.
  - **Default parameters:**
    - Walking speed 25 mm/s: *L. niger* averages 23.5 to 26 mm/s in an open arena
      ([2026 study](https://epub.uni-regensburg.de/79499/1/s00040-026-01106-9.pdf)).
    - Trail lifetime 47 min: value of Beckers et al. (1993), read in
      [Forster et al. (2014)](https://pmc.ncbi.nlm.nih.gov/articles/PMC4204274/), not in the
      original paper. `[pheromones] lifetime`, in seconds, replaces the `evaporation` rate.
    - Sensor distance 10 mm: measured on Argentine ants
      ([Perna et al., 2012](https://arxiv.org/abs/1201.5827)).
    - Spawn rate, turn rate, wander, give-up time and mark decay are only slowed down like
      the walking speed (÷ 2.4). They are provisional.
  - **Time:** 20 steps per simulated second instead of 60, speeds ×1 to ×120, ×10 at
    startup. Ants are drawn between their last two steps, so they still move smoothly.
  - Bevy caps the simulated time of a frame *after* applying the speed (0.25 s by default,
    which would limit ×60 to ×15 at 60 frames per second). The cap is now
    `[simulation] max_frame_time` × speed.
  - Legs are drawn at `[render] max_gait_rate` cycles per real second at most.
  - The HUD shows units, the time as `h:mm:ss` and a scale bar.
- **Why:** parameters in real units can be compared with published measurements. Real trails
  last much longer than a walk, so experiments need a faster clock.
- **Known limits, for the next steps:**
  - The home trail hardly fades any more and covers the map.
  - Ants keep going to an exhausted source, and circle there.
  - The effect of `wander_deg` depends on the number of steps per second.
- **Alternatives:** a configurable scale (one more setting, no use yet); longer steps when
  the simulation is sped up (results would depend on the speed).

## D-34 — One trail, path integration and relative perception
2026-12-26 · Accepted · Replaces the behaviour of D-21 and D-22

- **Decision:**
  - **One trail.** The home pheromone is gone. Ants bringing food home lay the only trail,
    and amounts add up.
  - **Path integration.** Each ant adds up its own moves to know where the nest is, with an
    error that grows with the square root of the distance (`path_error`). It forgets the
    error when it is back.
    - A wall in the way is followed until the ant can walk on toward the nest.
    - Where the nest is missing, or after going all around a wall, the ant searches wider
      and wider around the expected place. While lost, it lays no trail and follows any it
      meets.
  - **Relative perception (Weber's law).** An ant turns in proportion to
    `(left − right) / (left + right + threshold)`, so faint and strong trails of the same
    contrast are followed alike.
  - **Trails have a direction.** Ants follow them away from the nest, or toward it when they
    go home, and pay no attention to them when they face the wrong way.
  - **Imperfect following.** On 13 % of the trips, an ant explores instead (`ignore_trail`).
  - **Random turning no longer depends on the number of steps per second.**
  - The trail color is the one of food. Palettes saved with a `home` color still load.
- **Why:** no source found describes a home pheromone in *Lasius niger*. Workers use path
  integration, then visual memory
  ([study](https://pmc.ncbi.nlm.nih.gov/articles/PMC3291321)); 87 % of them followed a trail
  ([2026 study](https://epub.uni-regensburg.de/79499/1/s00040-026-01106-9.pdf)). The
  relative response was measured on Argentine ants
  ([Perna et al., 2012](https://arxiv.org/abs/1201.5827)).
- **Found while building it:** two trails can merge beside the nest. Without the rule on
  directions, ants walked past the nest from one source to the other, and nearly the whole
  colony got trapped.
- **Known limits:**
  - `turn_rate_deg`, `compass_rate_deg`, `wander_deg`, `path_error`, `threshold` and
    `give_up_time` are set by hand, not measured. Step 4 compares them with experiments.
  - In the maze, ants come home along the walls, a long way round: they have no memory of
    their route yet.
- **Alternatives:** keeping both models behind a setting (two models to maintain); a perfect
  memory of the nest (no search, unlike real ants).

## D-35 — Variable trail laying and U-turns
2026-12-26 · Accepted · Completes D-34

- **Decision:**
  - **Sugar content.** Each food source has one, in moles per litre (`sugar`, 1 when a map
    leaves it out). Ants lay 43 % more for rich food (1 M) than for poor food (0.1 M).
  - **Place.** An ant lays 22 times more at the start of its trip than at its end, and
    4 times more for food at 1 m from the nest than at 20 cm.
  - **Both ways.** Ants following a trail back to food they know mark it too (0.41 of what
    ants coming home lay), most beside the nest. Exploring ants mark nothing.
  - **Existing trails.** The stronger the trail, the less an ant adds (`crowding`).
  - **Silent trips.** On 30 % of the trips, an ant marks nothing.
  - **U-turns.** On a trail that leads away from where it wants to go, an ant may turn back,
    more often on a faint trail, and keeps to its new way for 1.5 s. Never beside a wall.
  - New map "Two sources": one rich, one poor, at the same distance.
- **Why:** measured on *Lasius niger*: sugar
  ([Beckers et al., 1993](https://www.doi.org/10.1007/BF01240531)); place, distance, existing
  trails and silent ants (14 to 70 %)
  ([Czaczkes et al., 2024](https://epub.uni-regensburg.de/59034/1/s00040-024-00995-y.pdf));
  marks on the way out
  ([Jones et al., preprint](https://www.biorxiv.org/content/10.1101/473579v1.full));
  U-turns matter more than marks in the choice of the short path
  ([Beckers et al., 1992](https://agris.fao.org/search/en/records/65dfc4d40f3e94b9e5dc267e)).
- **Known limits:**
  - **The rich source does not win.** It gets 50 % of the trips with 2,000 ants and 53 % with
    300 (10 runs each). Even with 11 times more marks for rich food, it gets 56 % and 68 %.
    The likely cause is the response of ants, proportional to the contrast between trails,
    which amplifies differences little. To be studied with step 4.
  - In the maze, U-turns lower the food delivered in 30 minutes by 9 % (8 runs).
  - No source found gives the frequency of U-turns: `u_turn_rate`, `u_turn_time`, `crowding`
    and `deposit` are set by hand. The shape of the decrease between the measured points
    is an assumption too.
- **Alternatives:** raising `sugar_effect` until the rich source wins (contradicts the
  measurements).

## D-36 — Validation bench
2026-12-26 · Accepted

- **Decision:** `crates/forage_bench` replays published experiments without a window and
  writes `docs/validation.md`: what was published, what the simulation gives, whether they
  agree.
  - Each experiment is a TOML file in `experiments/`: arena, duration, what to count,
    published results with their source, and what had to be assumed.
  - 12 runs each, with seeds 1 to 12. The report is the same whatever the number of threads.
  - "One side is chosen" means over 2/3 of the traffic, the limit used by
    [Dussutour et al., 2004](https://arxiv.org/pdf/cond-mat/0403142).
  - Failures stay in the report. They do not make the command fail: they show what is left
    to do.
- **Why:** so far, parameters were judged by eye. The behaviour of ants does not change here:
  measure first, correct next.
- **First results:** the choice of a branch is reproduced, on equal and unequal branches.
  The choice of a food source in the open is not, and there is far too much traffic.
- **Correction to D-35:** it blamed the proportional response to trails for the rich source
  not winning. In a draft, a steeper response (exponent 2) did not help, nor did leaving the
  nest from its centre at random. What is left to test: the time ants spend drinking and in
  the nest, recruitment, and a nest with a single entrance (step 5).
- **Known limits:** publications mostly say "always" or "most", with few numbers. Some sizes
  are assumed; each experiment tells which.
- **Alternatives:** tests in `forage_core` (too slow, and a failure would block unrelated
  work); running the bench inside the app (slower, and nothing to compare runs with).

## D-37 — Recruitment, roles, drinking and a sharper choice
2026-12-27 · Accepted · Replaces the response to trails of D-34 and the release of ants from the nest

- **Decision:**
  - **Roles.** `count` is the whole colony. 20 % of the workers forage; the others stay in
    the nest and are only counted.
  - **Recruitment.** Foragers wait in the nest. A few scout on their own (`scout_rate`);
    each ant back with food makes others leave (`recruits`, more for rich food), for about
    a minute (`recruitment_time`). An ant that brought food goes back to it; one that gave
    up waits again.
  - **Stops.** 60 s drinking at the food, 60 s unloading in the nest.
  - **Choice.** Ants compare both sides of a trail with the published choice function,
    `(offset + level)^2`, instead of in proportion.
  - **Bench.** In the arena experiments, a passage 1 cm wide links the nest to the arena.
    A sixth experiment, a T-maze, brings a published figure.
- **Why:**
  - The bench showed 17 times too much traffic, and no choice between two food sources.
  - Foragers are 20 % of the colony
    ([study](https://dipot.ulb.ac.be/dspace/bitstream/2013/296982/1/doi_280626.pdf)).
  - Ants drink for 38 to 94 s
    ([Mailleux et al., 2006](https://journals.biologists.com/jeb/article/209/21/4224/16321/Starvation-drives-a-threshold-triggering));
    60 s and 60 s come from the model of
    [Grüter et al., 2012](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501).
  - Choice function: [Dussutour et al., 2004](https://arxiv.org/pdf/cond-mat/0403142). The
    proportional response was measured on Argentine ants.
- **Results:** 4 of 7 published results are reproduced, instead of 2 of 6: see
  `docs/validation.md`. Traffic went from 1,714 to 58 crossings per minute.
- **Known limits:**
  - **The rich source does not always win.** In a draft with 40 runs, it won 19 times and
    the poor one 15 times. Marks would have to differ by about 4 times, instead of the 1.43
    measured.
  - Ants are too decisive in the T-maze: 86 % at the leading feeder instead of 63 %. The
    study explains lower values by crowding at the feeders, which is not simulated.
  - The passage is an assumption. Without it, ants leave the nest in every direction and
    the colony chooses no source: this is still so on the open maps.
  - `scout_rate`, `recruits`, `recruitment_time` and `choice_offset` are set by hand.
  - Hunger is not simulated.
- **Alternatives:** raising `sugar_effect` until the rich source wins (contradicts the
  measurements); drawing every worker in the nest (nothing to see, slower).

## D-38 — Ants remember the way to their food
2026-12-27 · Accepted · Completes D-34 and D-37

- **Decision:**
  - **Learning.** An ant notes the places it passes on its way out, every 15 mm, without
    loops. When it finds food, this becomes its route; a shorter way to the same source
    replaces it.
  - **Way out.** It follows its route on 74.6 % of the trips after one visit and 95.3 %
    after three, whatever the trail. Otherwise it follows the trail as before.
  - **Way home.** Straight to the nest, as before. If a wall stands in the way, it joins its
    route and retraces it, and does so from the start on the next trips.
  - **Forgetting.** An ant that gives up searching forgets its source. One that is stuck for
    15 s gives up its route for the trip.
- **Why:**
  - 74.6 % and 95.3 % are measured on *Lasius niger*, whose memory mostly wins over the trail
    when they disagree
    ([Grüter et al., 2011](https://link.springer.com/article/10.1007/s00265-010-1020-2)).
  - Its foragers soon rely on what they remember rather than on the trail
    ([Aron et al., 1993](https://link.springer.com/article/10.1007/BF01253900)).
  - Both studies are known from search summaries only; the full texts were not read.
- **Results:**
  - 5 of 7 published results are reproduced, instead of 4: see `docs/validation.md`.
  - Maze: 7 runs of 8 bring back all the food within 4 hours. Without memory, 375 to 585
    units of 2,000.
- **Known limits:**
  - "Always" is checked on 12 runs. Over 40, ants stay on the poor source 38 times (33
    without memory), and choose one of two identical sources 36 times (39 without).
  - The rich source wins 24 times out of 40, and the T-maze is still too decisive (78 %).
  - Ants that give up without food have no route: in the maze, some take over 15 minutes
    to find the nest.
  - Real ants remember what they see. Here they know exactly where each place is.
  - The way home, and the 15 mm, 150 mm and 15 s, are assumptions.
  - Experienced ants also walk faster on a trail; this is not simulated.
- **Alternatives:** always retracing the route home (in a draft, about 20 % slower on the
  double bridge); straight home only, without the route (no gain in the maze).

## D-39 — Contacts and crowding
2026-12-27 · Accepted · Completes D-35 and D-37

- **Decision:**
  - **Room at the food.** Each ant drinking takes 2 mm of the edge of the source
    (`drinking_space`); a map can set the number of `places` instead. An ant that finds no
    room wanders for the rest of its trip, without following or laying any trail. It drinks
    if a place frees up where it is.
  - **Contacts.** Two ants that meet head-on both stop for 0.45 s.
  - **Marks.** An ant lays 45 % fewer marks after 10 contacts over 20 cm, and fewer still as it
    meets more ants.
  - **Bench.** The T-maze is now run with 1, 3, 9 and 27 drinking holes per feeder, for 8
    ants each, and measured as in the study: the share of the ants drinking at the feeder
    that led 5 minutes after the first drink.
- **Why:**
  - 8 ants per hole, and ants that leave a full feeder without food:
    [Grüter et al., 2012](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501).
    Wandering without a trail is the rule of their model.
  - 0.43 to 0.48 s lost per contact:
    [Dussutour et al., 2005](https://journals.biologists.com/jeb/article/208/15/2903/15758/Temporal-organization-of-bi-directional-traffic-in).
  - 45 % fewer ants laying marks after 10 contacts over 20 cm:
    [Czaczkes et al., 2013](https://www.socialinsect-research.com/resources/Publications/Czaczkesetal.2013b.pdf).
- **Results:**
  - T-maze: 50, 51, 54 and 80 % at the leading feeder, for 51, 59, 62 and 63 % published.
    The more room, the more ants gather on one side, as in the study, but only the first
    value agrees.
  - 4 of 10 published results are reproduced: see `docs/validation.md`. It was 5 of 7
    before. The T-maze adds three checks, of which one agrees; two results that must
    "always" happen now have exceptions.
- **Known limits:**
  - Crowding does not explain the 63 % with 27 holes: such feeders are hardly ever full.
    What is missing is not known.
  - Over 40 runs, ants stay on the poor source 35 times (38 before) and choose one of two
    identical sources 39 times (36 before): these differences may be due to chance.
  - 2 mm per ant and 4 mm for a contact are assumptions, as is the way the effect of
    contacts fades (over 20 cm).
  - The study counts ants that lay marks or not; here every ant lays fewer.
  - Ants do not push each other aside nor form lanes, and do not follow walls on purpose.
- **Alternatives:** 3 mm per ant (in a draft, the double bridge took about 30 % longer).

## D-40 — Hunger of the colony
2026-12-27 · Accepted · Completes D-37

- **Decision:**
  - The colony is more or less full, from 0 (starved) to 1. It is full with 2 loads per
    worker (`full_loads`; 0 turns hunger off), and starts starved (`start_fullness`).
  - **Trips.** They drop in proportion to fullness, down to 18 % when the colony is full
    (`full_exits`): fewer foragers scout or answer recruitment, and fewer go back to the
    food after unloading.
  - **Unloading.** It takes longer as fewer ants have room for the food: `unload_time`
    divided by the room left, 10 minutes at most (`longest_unload`).
  - **Digestion.** Fullness decreases exponentially, with a mean time of 4 days
    (`digestion_days`).
  - **Trails.** Hunger does not change them.
  - **Bench.** The five experiments whose results vary most now run 40 times instead of 12.
- **Why:**
  - An ant brings 0.9 µl per trip after 4 days without food, and drinks 1.8 µl at most:
    2 loads fill a worker. As many ants lay a trail after 1, 4 and 8 days (88, 93 and 87 %)
    ([Mailleux et al., 2006](https://journals.biologists.com/jeb/article/209/21/4224/16321/Starvation-drives-a-threshold-triggering)).
  - Hunger changes how nestmates answer recruitment
    ([Mailleux et al., 2011](https://link.springer.com/article/10.1007/s00040-011-0177-7),
    known from a search summary only).
  - Trips: 0.8 + 3.6 × (1 − fullness), so 18 % are left when full; unloading slows down with
    the room left. Both are measured on another species, *Camponotus sanctus*
    ([Greenwald et al.](https://arxiv.org/html/2107.11075v1)).
  - With 12 runs, 7 of 10 published results seemed to be reproduced; three of them do not
    hold over 40 runs.
- **Results:**
  - 4 of 10 published results are reproduced, as before: see `docs/validation.md`.
  - Large sources are no longer emptied: about 3,700 of 5,000 units after 6 hours on the
    double bridge, instead of all of them within 2 hours.
- **Known limits:**
  - Traffic on the bridge drops to 21 crossings per minute (52 before). The published
    figure is about 100 at most: this is further from it.
  - T-maze with 9 holes: 72 % at the leading feeder, instead of 54 % (published: 62 %).
  - Every worker is supposed to fill up; 4 days and 10 minutes are assumptions.
  - Fullness is the same for the whole colony; what each ant holds is not simulated.
- **Alternatives:** 1 load per worker (in a draft, 13 crossings per minute); hunger off by
  default (the colony would never stop).

## D-41 — Settings chosen by hand, fitted to the published results
2026-12-27 · Accepted · Changes values of D-35 and D-37, corrects D-40

- **Decision:** new values for the settings that no source gives. Measured values do not
  change.

  | Setting | Before | Now |
  |---|---|---|
  | `scout_rate` | 1 | 2 |
  | `recruitment_time` | 60 | 20 |
  | `u_turn_rate` | 0.5 | 1.1 |
  | `deposit` | 3 | 2.3 |
  | `crowding` | 30 | 140 |
  | `choice_offset` | 1 | 0.5 |

  `recruits` was part of the search too, and stays at 0.4.
- **How:** 28 random combinations, 40 runs each, compared with five experiments of the
  bench (two identical sources, rich and poor, rich one later, T-maze with 9 and 27 holes).
  The best four were run again with 40 other seeds, and the rounded values of the best of
  them with 40 more.
- **Results:**
  - 7 of 10 published results are reproduced, instead of 4: see `docs/validation.md`.
  - On runs that were not used for the search, ants always stay on the poor source, and 62
    and 65 % of them are at the leading feeder with 9 and 27 holes (published: 62 and 63 %).
- **Correction:** D-40 says that 21 crossings per minute on the bridge is too few. The
  published 100 is the top of the axis of a figure, not a mean. 500 workers that get full
  with 1,000 loads cannot average more than 33 crossings per minute over an hour.
- **Known limits:**
  - The bench was used to choose these values: a good score now proves less. An experiment
    that was never used would be a real test.
  - The rich source still does not always win, and 3 holes give 52 % (published: 59 %). No
    combination corrects them: a behaviour is missing.
  - Other combinations did almost as well: these values are not the only possible ones.
  - In the maze with 2,000 ants out at once, a few more of those bringing food take over ten
    minutes to get home (7 to 36, instead of 2 to 21).
- **Alternatives:** changing one setting at a time (none is enough); fitting measured values
  too (they would no longer be measured).

## D-42 — An exam for the simulation
2026-12-27 · Accepted · Completes D-36 and D-41

- **Decision:** the bench gets experiments marked `exam = true`, reported apart with their
  own score. **They must never be used to choose parameters.** If one ever is, it leaves the
  exam and another one must be found.
- **Why:** the parameters of D-41 were chosen with the other experiments. Only results that
  were not used can tell whether the simulation predicts.
- **Experiments:**
  - Equal branches 6 and 3 mm wide (Dussutour et al. 2004): most runs use both branches.
  - A feeder with three times more holes, added 15 minutes after the first is found (Grüter
    et al. 2012): most ants move from 1 to 3 holes, and stay with 9 then 27.
- **Results:** 3 of 4 are predicted. With 6 mm, only 4 runs of 12 use both branches.
- **Known limits:**
  - 3 mm is right for a wrong reason: real ants push each other to the other branch. The
    simulation gives the same result without any contact between ants.
  - 1 then 3 holes says little: both feeders are full, and ants split like the places do.
  - 9 then 27 holes uses the same maze as experiments used for D-41, in a new situation.
  - The bridges use cells of 1 mm instead of 2, for the narrow branches.
- **Alternatives:** a separate folder and command (easy to forget); keeping back some runs of
  the known experiments (it tests luck, not a new situation).

## D-43 — Temperature, day and night
2026-12-27 · Accepted

- **Decision:** a `[climate]` section, and sliders at the top of the Parameters page.
  - **Temperature:** 25 °C by default. This is the `reference`: every other parameter is
    given at this temperature, so nothing changes until it is moved.
  - **Speed:** × 1.8 for 10 °C more, up to 42 °C.
  - **Trips:** most from 26 to 30 °C, none at 5 °C and below nor at 42 °C and above, in
    proportion between. This applies to scouts, recruits, and ants about to go back to the
    food. Ants already out come home.
  - **Trails:** they vanish as much sooner as ants walk faster.
  - **Day and night**, off by default: the temperature follows a 24-hour wave (± 6 °C, hottest
    at 15:00, start at 8:00) and the scene darkens at night.
- **Sources:**
  - Speed: about twice as fast for 12 °C more in *Lasius flavus*, a related species
    (https://www.biorxiv.org/content/10.1101/2025.03.24.645078v1.full).
  - Trips: *Lasius niger* most active from 26 to 30 °C (Trigos-Peral et al. 2024,
    https://pubmed.ncbi.nlm.nih.gov/38242447/).
  - Only search summaries of both were read: the full texts were not.
- **Results** (double bridge, loads in one hour, 4 runs): 148 to 168 at 10 °C, 568 to 615 at
  15 °C, 2,034 to 2,199 at 25 °C, 2,217 to 2,419 at 28 °C, 361 to 451 at 38 °C, none at 5 and
  42 °C. The bench gives exactly the same report as before.
- **Known limits:**
  - Assumed: 5 and 42 °C, the effect on trails, 25 °C for the measured values, and the
    straight lines between the bounds.
  - Drinking, unloading and digestion do not depend on the temperature.
  - The night acts only through the temperature: sources disagree on activity at night.
  - The temperature is the same everywhere. No rain and no wind.
- **Alternatives:** a table of measured speeds for *Lasius niger* (none found); less activity at
  night whatever the temperature (sources disagree).

## D-44 — Settings drawer
2026-12-27 · Accepted · Completes D-30

- **Decision:**
  - **Framing:** when the drawer is open, the map is framed beside it. The view keeps the
    width covered by the drawer; zoom and drag work as before.
  - **Settings** are a table (`ui/parameters.rs`): group, name, unit, bounds, explanation. Six
    groups fold; Climate and Colony are open at first.
  - **Names** are written before the slider, and units after the value. Shares are in percent.
  - **Changed values:** the name takes the accent color, a button goes back to the default,
    and the title of the group counts them, even when it is folded.
  - **Check boxes** have an outline and square corners.
  - **Statistics** are in three groups, and each chart gives its highest value.
- **Why:** the drawer hid the food of the double bridge; 34 settings were in one list, with
  names such as "marks if crowded"; nothing told which ones had been moved; an empty check
  box had a contrast of 1.5 with the panel.
- **Known limits:** in the smallest window (900 × 600) the map is about 45 % smaller while the
  drawer is open. Which groups are open is forgotten when the application closes.
- **Alternatives:** a page per group (more clicks to compare settings); hiding advanced
  settings behind a switch (they would be harder to find).

## D-45 — Going back after a restart, end of the food
2026-12-27 · Accepted · Completes D-32

- **Decision:**
  - **Restart** (key, drawer, pause menu) and **new seed** still act at once, and show a
    notification with an Undo button for 8 seconds (`ui.action_duration`). The run that ended
    then goes on exactly where it was, with its charts.
  - The run is forgotten when the notification leaves, and when the map changes: edit, undo,
    other map. After two restarts in a row, the first run is the one that comes back.
  - **Play**, on the home screen, starts without offering anything.
  - **End of the food:** a notification gives the time when ants take the last of it.
  - **Controls page:** one grid, so that columns line up between sections.
- **Why:** one press on R lost a run of several hours; nothing told that the food was gone.
- **Known limits:** settings changed after the restart stay as they are when the run goes on.
- **Alternatives:** asking before each restart (in the way of a frequent action); keeping
  several runs (more memory, and a list to manage).

## D-46 — Card bridge, by day and by night
2026-12-27 · Accepted · Completes D-27, replaces its startup palette

- **Decision:** a palette has a `ground`, chosen with it in Look:
  - **card**: ants walk on card cut out above a bench. Walls are the places without card, in
    the shadow of its edges. Two palettes: "Card · Night", at startup (light ants on dark
    card), and "Card · Day" (dark ants on white card).
  - **glow**, the default of the key: the ten palettes that existed, unchanged.
  - Card has no glow, bloom, vignette nor grid. The nest is a hole, and food a drop whose area
    is the amount left. Trails may have their own color.
  - A palette may replace the colors of panels, text and errors. Panels can be light.
  - The scale bar has a panel, to be readable on any ground, day and night.
- **Why:** the owner wants the simulation close to real life. In published experiments, *Lasius
  niger* walk on a card bridge and white paper, while most similar simulators glow on black.
  White is tiring in a dark room, so the same scene also exists in dark.
- **Known limits:** these palettes do not follow the simulated time of day, which lays its own
  veil on any palette. Colors of panels and text are changed in the file, not in the editor.
  Home screen, buttons, font and icon come in the next pull request.
- **Alternatives:** soil with raised walls, and the dark look before in plain colors (both
  built, then dropped by the owner for the two cards); a separate "style" setting beside the
  palette (most palettes would be unreadable on white).

## D-47 — Home screen, menus and buttons
2026-12-27 · Accepted · Completes D-30, D-44 and D-46

- **Decision:**
  - **Home:** the menu is on the left and the map on the right, without veil. The view already
    makes room for a panel on the right (`CameraView::covered`); a negative width makes it on
    the left. The Look page also stays beside the map.
  - **One main button** per menu, Play or Resume, filled with the accent. The others are lines
    whose frame shows under the cursor. What leaves (Main menu, Quit) is apart, at the end.
  - **What is selected** is filled with the accent, its text black or white, whichever has the
    best contrast (WCAG 2). Buttons take the tint of their panel; panels have a neutral edge.
  - **Day or night:** a palette may name its `pair`; a sun or moon button of the top bar
    switches to it. It is hidden for palettes without a pair.
  - **Font:** Instrument Sans (OFL, embedded) replaces Inter.
  - **Icon:** an ant on its trail, on the card bridge (`assets/icon`).
- **Why:** the menu was laid over the walls of the map, Play looked like Quit, and the selected
  speed or tool was hard to see on light panels.
- **Known limits:** macOS shows no icon: the Dock takes it from an application bundle, or from a
  system call that needs `unsafe`, which the workspace forbids. The icon needs `winit` as a
  direct dependency, in the version of Bevy.
- **Alternatives:** a veil or a panel behind a centred menu (hides the map); following the
  light or dark mode of the system (the choice of the user would be lost at each start).

## D-48 — Ants push each other out of narrow branches
2026-12-27 · Accepted · Completes D-36 and D-42

- **Decision:**
  - When two ants meet head-on, the one that has just entered a narrow branch is pushed to
    another branch with a chance of 57 % (`push_chance`), measured by Dussutour et al.
    (Nature 2004). It walks back to the fork, enters the other branch and goes on.
  - A branch is narrow when no free disc of `push_width` (8 mm) holds the place. The study saw
    pushing at 6 mm and less, and practically never at 10 mm: 8 is between them.
  - A fork is a place with three separate ways or more. Only ants that enter a branch are
    pushed, not those that leave one.
- **Why:** on narrow bridges, pushing is what the study found to share the traffic between both
  branches. The simulation missed that result with 6 mm.
- **Results:** with 6 mm, 36 runs of 60 use both branches, instead of 21 without pushing. The
  chance is the published one, and nothing was adjusted to reach this result.
- **Exam:** the 6 and 3 mm bridges leave it, as D-42 asks, since the rule comes from their
  study. A new one enters it: with branches of 3 and 10 mm, ants choose the wide one.
- **Known limits:**
  - The new experiment passes with and without pushing: it says nothing about this rule. Its
    study was only read through a review.
  - The distance that counts as "just entered" (12 mm) and the width of 8 mm are assumptions.
  - When both arms of a fork are opposite, like in a T, nobody is pushed.
  - Walls drawn with large cells make widths imprecise.
- **Alternatives:** a U-turn of the pushed ant (the study shows that it does not share the
  traffic); full collisions between bodies (slower, and no published figure to check them).

## D-49 — Births and deaths of workers
2026-12-27 · Accepted · Completes D-40

- **Decision:** a new section `[colony]`.
  - **Deaths:** a worker lives 550 days on average (one to two years for this species), and
    three times less while it is outside. The place of a dead forager is taken by another
    worker, as long as there are enough of them.
  - **Births:** the queen lays 20 eggs a day when the colony is full, fewer when it is hungry.
    An egg takes 35 days on average to become a worker. A run starts with the brood of a colony
    that was fed until then.
  - The number of workers changes the number of foragers and the food needed to fill the
    colony. The panel shows workers, brood, births and deaths.
- **Why:** a colony lives with what its foragers bring. Until now, food changed nothing to its
  size.
- **Known limits:**
  - Only the lifespan comes from a source on this species (AnAge). The risk outside is known to
    be higher, but no figure was found. The number of eggs is chosen so that a colony of about
    10,000 workers is stable. The duration of the brood comes from an observation at 25 °C.
  - These changes are slow: a few workers a day out of 2,000. They show in long runs only.
  - Temperature does not change the brood, and there is no winter rest. Real larvae need
    protein; here, all food is sugar.
- **Alternatives:** faster births and deaths to see them in minutes (not real; the settings
  allow it); a death by age (needs the age of each worker, and its distribution was not found).

## D-50 — Following one ant
2026-12-27 · Accepted · Completes D-47

- **Decision:** a fifth tool, Follow. A click picks the nearest ant out of the nest; the view
  goes closer and stays on it, until the view is moved by hand. A card tells what the ant is
  doing, and the way it walked since it left the nest is drawn. Ants get an `id`, since their
  place in the list changes when others die.
- **Why:** the map shows a crowd. Rules such as contacts, pushing, memory or searches are only
  understood by watching one ant.
- **Known limits:** in the nest, ants are not drawn: the view waits for the ant to leave. At
  high speeds, the way is drawn with one point per image, so its corners are cut.
- **Alternatives:** picking an ant with any tool (a click also paints walls); several ants at
  once (their ways hide each other).

## D-51 — Charts of the whole run, and CSV export
2026-12-27 · Accepted · Completes D-49 and D-50

- **Decision:**
  - The history covers the whole run. When it holds more points than `[stats] history`, every
    other one is dropped and the next ones are twice as far apart.
  - Four charts: food per minute, ants outside and carrying, workers, and how full the colony
    is. Their time is in hours after three hours.
  - A button writes the points to a CSV file of `[stats] exports`. A file is never replaced.
- **Why:** only the last hour was kept, while the colony fills in hours and grows in days. The
  numbers could not leave the application.
- **Known limits:** long runs lose detail: after a day, points are 160 seconds apart, and the
  delivery rate shown is renewed as rarely.
- **Alternatives:** every point (memory grows without end, and charts slow down); a fine history
  of the last hour beside a coarse one of the run (two sets of charts to explain).

## D-52 — Pictures of the scene
2026-12-27 · Accepted · Completes D-47

- **Decision:** a key (F12) and a button of the top bar save what the window shows, without
  the interface, as a PNG file of `[capture] directory`. The interface is not drawn during the
  frame that is saved. A file is never replaced.
- **Why:** pictures to share should show the ants, not the buttons.
- **Known limits:** the picture has the size of the window. The interface may blink.
- **Alternatives:** a second rendering of the whole map in a chosen size (another camera to keep
  in step with the first); keeping the interface (the system can already do that).

## D-53 — The followed ant stands out, with a close view
2026-12-27 · Accepted · Completes D-50

- **Decision:** while an ant is followed, the others fade (`[follow] others_opacity`) and it is
  drawn over them, in a ring of the color of the ants. Its card shows a close view of it: a second
  camera, centred on the ant, draws the scene in an image. It only works while an ant is followed.
- **Why:** on a busy trail, a thin ring in the color of the trail was lost among the ants. The
  close view shows the ant without leaving the view of the whole map.
- **Details:** rings and ways are on their own layer, which the close view does not draw. The
  interface is now attached to the main camera by name, not to the first camera found.
- **Known limits:** ants may overlap, at a source above all: the close view then shows a heap.
- **Alternatives:** a larger ant (false scale); a darker map (hides the trail that it follows).

## D-54 — An interface that explains itself
2026-12-27 · Accepted · Completes D-46 and D-47

- **Decision:** after a review of every screen with the eyes of a newcomer:
  - the first tool is "Follow an ant", no longer the wall brush: a first click looks at an ant,
    and no longer draws a wall by surprise;
  - the tool bar says what a click does with the selected tool;
  - one line under the top bar tells what the colony is doing (looking for food, first find,
    trail in use, food gone, well fed). `[ui] story`, or a box of the Look page, removes it;
  - the statistics have their own button, beside the settings;
  - the home screen says in one sentence what the simulation shows.
- **Why:** the first minutes look empty, and nothing explained that scouts find food by chance.
  Icons alone did not say what the mouse would do.
- **Known limits:** the line describes the whole colony, not each source. The box is not
  remembered from one session to the next, like the one of the trail.
- **Alternatives:** a guided tour at the first start (to be clicked away before seeing an ant).

## D-55 — Desktop applications for macOS and Windows
2026-12-27 · Accepted · Completes D-47

- **Decision:** `packaging/macos.sh` makes `AntColony.app`, `packaging/windows.ps1` makes a
  folder with `AntColony.exe`; both are zipped. The workflow `apps.yml` builds them on GitHub: by
  hand, or for a tag `v*`, which prepares a draft release. The owner publishes it.
- **Files of the user:** built with the feature `desktop`, the program works from the folder of
  the application for this user (`~/Library/Application Support/AntColony`,
  `%APPDATA%\AntColony`), because a desktop application is started from a folder where it cannot
  write. The button "Files" of the Map page opens it. Without the feature nothing changes: paths
  are relative to the folder of the terminal.
- **Nothing beside the program:** maps, fonts and the configuration were already inside it.
- **Visual C++:** its library is linked into the Windows program (`.cargo/config.toml`), since a
  new computer may not have it.
- **Known limits:** the applications are not signed by a paid developer account, so macOS and
  Windows warn at the first start. Pull requests only build Windows: macOS minutes cost more.
- **Alternatives:** `cargo-bundle` or an installer (one more tool, for one file to copy);
  building for Windows from a Mac (another compiler to install, never tried on real Windows).

## D-56 — What the followed ant feels, instead of a close view
2026-12-27 · Accepted · Replaces the close view of D-53

- **Decision:** the card of the followed ant no longer magnifies the scene. It draws the ant from
  above, always facing up, with its senses: the trail at each antenna, the crop that fills as it
  drinks, the real nest on a ring (house) and where the ant believes it is (needle). The card also
  tells how far off that belief is.
- **Why:** the owner did not like the close view, which only repeated the scene in larger. What an
  ant perceives cannot be seen on the map, and it explains what the ant does next.
- **True to the rules:** the drawing shows the levels that steer the ant, read by the same code
  (`Simulation::smell`). On a trip during which it ignores trails, it smells nothing.
- **Known limits:** an ant in the middle of a thin trail may smell nothing: its antennae reach
  10 mm ahead on both sides. Faint trails are drawn stronger than they are, to be visible.
- **Removed:** the second camera, its image and its settings (`magnifier_*`).
- **Alternatives:** a written diary of its trips (needs reading, while the ant walks on).

## D-57 — Reverting goes back to the last save
2026-12-28 · Accepted · Changes D-25

- **Decision:** `revert_map()`, "Revert map" and "Discard" drop the edits made since the map was
  loaded **or saved**. They used to rebuild the map that was loaded, whatever was saved since.
- **Why:** after "Save as", the saved map is the one selected in the catalog. Discarding later
  edits brought back the map it was drawn from, under the name of the saved one.
- **Known limits:** going back to the first map after a save takes selecting it in the list.

## D-58 — Published experiments in the application
2026-12-28 · Accepted · Completes D-36 and D-42

- **Decision:** a page "Experiments" lists the published experiments of `experiments/`. A click
  replays one. A card tells what the publication reports, and counts the same events in this run.
  The clock stops at the end of the experiment.
- **Why:** the comparison with real ants is what sets this project apart, and it could only be
  seen from the command line.
- **The same counting:** `forage_viz` uses the `Observer` of `forage_bench`, which also makes the
  validation report. A replay starts with seed 1, the parameters of the configuration and the grid
  of the experiment: it is the first run of the report. A test checks that both count the same.
- **Changes by hand:** editing the map or a parameter stops the counting, and the card says so. A
  restart brings the published experiment back. The parameters set before are given back when
  another map is loaded.
- **Food that comes late** is brought by `Simulation::bring_food`: it is not an edit of the map, so
  nothing asks to save it, and a restart takes it away.
- **Known limits:** one run is not a proof. Publications tell what happens in most runs, so the card
  shows the shares without judging them; the report does, over 12 to 40 runs. With another
  `ticks_per_second`, a replay is no longer the exact run of the report.
- **Alternatives:** showing the report only (nothing to watch); several runs at once in the
  application (slow, and the bench does it).

## D-59 — Traffic map
2026-12-28 · Accepted

- **Decision:** the ground shows the trail, the traffic or nothing (key `G`, or the Look page). The
  traffic is how many times ants entered each cell of the trail grid since the start of the run.
- **Why:** the trail is what ants smell now. It evaporates, so it hides where they walked before,
  and the searches that found nothing.
- **Counting entries, not time:** an ant that waits or drinks would otherwise make its cell look busy.
  Each step is counted, at every speed.
- **Scale:** logarithmic, then contrasted (`[render] traffic_contrast`), against the busiest cell. Only
  the busiest roads are bright, and a few ants still show.
- **Known limits:** the scale follows the busiest cell, so two runs cannot be compared by their
  brightness. The layer is not remembered at the next start.
- **Alternatives:** both layers at once (their colors mix); a map of the last minutes only (close to
  the trail).

## D-60 — True colors of translucent panels
2026-12-28 · Accepted · Completes D-30 and D-46

- **Decision:**
  - The colors that egui hands to the renderer are corrected in one place (`ui/blend.rs`):
    translucent ones are multiplied by their opacity in linear light, the way the camera blends.
  - The mark of an information message has the color of the text. The accent is left to what is
    selected or measured, since it is red in "Card · Day", like errors.
  - Previews of maps fill the walls of card with their color, as in the scene.
- **Why:** egui multiplies sRGB values. Any translucent light color came out darker: the panels
  of "Card · Day" were grey, disabled buttons were darker than the others, and lists ended with a
  dirty band.
- **Known limits:** colors are corrected at the corners of the shapes and interpolated between
  them, which is wrong in the middle of a fade. Lists therefore end without a fade, and their
  scroll bar always shows (`[ui.style] scroll_bar_opacity`).
- **Alternatives:** opaque panels, no fades and other disabled buttons in light palettes (as many
  exceptions to remember); another shader (a copy of the one of `bevy_egui` to maintain).

## D-61 — One way to each page
2026-12-28 · Accepted · Changes D-24, D-26 and D-54

- **Decision:**
  - One button of the top bar opens the panel; its tabs choose the page. Stats is the first one.
  - Maps are chosen in the Maps page only. The Map tab names the map, tells whether it has
    unsaved edits, and opens that page.
  - A page of the menus opened from the simulation (help key, "All maps") goes back to it, paused
    or not as before. Opened from a menu, it goes back to the menu.
  - "Revert map" needs an edit. The button of the parameters says "Reset parameters".
  - The color editor of the Look page is folded at first.
- **Why:** two buttons and four tabs led to the same panel, and "Settings" was lit for pages that
  are not settings. Maps had two lists, one without previews. F1 pressed twice did not resume.
- **Known limits:** changing map from the panel takes one more click than with the former list.
- **Alternatives:** a button per page (the smallest window has no room for them); keeping the list
  in the panel (two places to keep alike).

## D-62 — Layout beside the panel
2026-12-28 · Accepted · Completes D-44 and D-54

- **Decision:**
  - With the panel open, the tool bar moves to the middle of the space left, like the map and the
    line that tells the story. It stays in the middle of the window when it does not fit there
    (food tool in a small window); the panel then ends above it.
  - The top bar shows the current speed among the presets when it is another one. When the
    window is too narrow, it drops the names of the counters, then the temperature.
  - Statistics are in two columns, numbers aligned on the right.
- **Why:** at 900 × 600 the tool bar cut the panel for a few pixels. A speed set with the slider lit
  no button, so the bar no longer told it. The charts were below the bottom of the panel.
- **Known limits:** the tool bar moves when the panel opens.
- **Alternatives:** a tool bar on the left edge (covers the nest of most maps); a slider in the top
  bar (no room in the smallest window).

## D-63 — Ants taste food, and may refuse it
2026-12-28 · Accepted · Completes D-35, D-37 and D-40

- **Problem:** the rich source won 26 runs out of 40 against the poor one, instead of always. D-41
  found no setting that corrects it: "a behaviour is missing". Over 80 runs, the winner was mostly
  the source found first: the rich one won 36 times out of 44 when it was, 12 out of 36 otherwise.
- **Decision:** an ant that reaches a source tastes it. It drinks, or walks on without following
  trails and leaves that source alone for the rest of the trip. The chance to drink is
  `1 / (1 + (h / sugar)^accepted_power)`. An ant whose last load had the same sugar content
  always drinks.
- **Measured:** ants on natural trails accept 12 % of drops at 0.125 mol/L, 28 % at 0.25, 55 % at
  0.5, 76 % at 1 and 88 % at 2 ([Urban Ecosystems 2026](https://d-nb.info/1397739622/34), mean of
  urban and rural colonies, read on figure 1). `h = 0.45` and a power of 1.44 pass within 3 points.
- **Compared with what the colony eats:** `h` grows with the mean sugar content of the food in store:
  `h = accepted_half * stored / usual_sugar`. A starved colony takes anything. Studies tell that
  ants that expect rich food accept less poor food, and that food shared in the nest changes what
  they expect. Only their summaries could be read.
- **Tried first:** the measured curve alone, whatever the colony eats. The rich source won 40 runs
  out of 40, but ants no longer stayed on a poor source found first: 0 out of 40, published: always.
- **Results** on 160 seeds that were never used, before and after:

  | Experiment | Before | After |
  |---|---|---|
  | Rich and poor source together: the rich one wins | 100 | 148 |
  | Poor source first, rich one later: they stay on the poor one | 159 | 149 |

  The report still has 9 results of 12, and the exam 3 of 3: "always" needs every run.
- **Known limits:**
  - That `h` is proportional to the food in store is an assumption: only the direction is known.
  - `usual_sugar = 1` is one too: the food of the measured colonies is not known. With 0.5 and 1.5,
    the rich source wins 37 and 32 runs of 40, and ants stay on the poor one in 29 and 39.
  - The study does not tell how long an ant remembers that it refused.
  - Ants at the leading feeder of the T-maze are 59 % with 9 and 27 holes, instead of 64 and 65
    (published: 62 and 63).
- **Alternatives:** raising `sugar_effect` (contradicts a measure); fitting `usual_sugar` to the
  experiments (they would prove less).

## D-64 — Card of an experiment in small windows
2026-12-28 · Accepted · Completes D-58 and D-62

- **Decision:** the card of the experiment being replayed folds. Folded, it keeps its name, the
  counts and the progress. It starts folded when the drawer leaves less than `[ui]
  experiment_room` pixels, until the user unfolds or folds it. The line that tells what the
  colony is doing leaves when a card would cover it.
- **Why:** at 900 × 600 the card hid the nest and half of the bridge whose ants it counts.
- **Known limits:** the choice to fold is forgotten when the application closes.
- **Alternatives:** framing the map beside the card (with the drawer open, 240 pixels are left).

## D-65 — Places at a food source, and the ants of the T-maze
2026-12-28 · Proposed · Completes D-39, D-41 and D-42

- **Problem:** with 3 holes per feeder, ants split evenly (50 %) instead of 59 %. Both feeders were
  full for 40 minutes, so no side could lead. In the study they never are: figure 2B shows about 25
  ants drinking at the peak with 3 holes and 40 with 9 or 27. We had 48 and about 95.
- **Decision:**
  - **Places.** An ant that reaches a source tries `place_tries` places, then leaves without
    drinking if all are taken: its chance to leave is the share of places taken, to this power. It
    leaves that source alone for the rest of the trip. Until now, it left only when all were taken.
  - **T-maze.** The size of the platforms and feeders is the published one. 7 % of the workers
    bring food there (`forager_share` of an experiment), instead of 20 %.
- **Values:** all come from figure 2, read by eye, not from the share at the leading feeder.
  7 % is the best of 5, 6, 7 and 8 % for the ants drinking (2B). 2 places is the median of what the
  ants leaving without food (2D) give at 6 points, which range from 0.8 to 6.
- **Ants drinking** at both feeders, 28 runs (published, then simulated):

  | Holes | 15 min | 30 min | 45 min | 60 min | 90 min | 120 min |
  |---|---|---|---|---|---|---|
  | 3 | 20, 29 | 26, 34 | 24, 31 | 19, 26 | 14, 17 | 12, 10 |
  | 9 | 40, 38 | 40, 45 | 33, 34 | 23, 24 | 13, 13 | 11, 10 |
  | 27 | 39, 38 | 39, 45 | 35, 33 | 25, 24 | 13, 13 | 11, 9 |

- **Going home.** 47 % of the ants that find no place go home (`turned_home`) and keep the memory of
  their way; the others look for another source. It is the mean of the 9 points of figure 2F.
- **Results, worse:** 7 results of 12 instead of 9. The exam stays at 3 of 3, but ants now stay at 9
  holes in 14 runs of 24 instead of 24. The share at the leading feeder is 50, 50, 55 and 57 %
  (published: 51, 59, 62 and 63). The former agreement relied on more than twice too many ants.
- **Why no side leads:** one visit is enough to change the habit of an ant. With 9 holes, of the ants
  turned away from the leading feeder that then drank, 91 % did so at the other one, and they go
  back where they last drank in more than 9 trips out of 10.
- **Tried, not kept**, 28 runs each (leading feeder with 3, 9 and 27 holes):

  | Change | 3 | 9 | 27 |
  |---|---|---|---|
  | This decision | 50 | 54 | 55 |
  | An ant changes its habit after 2 visits elsewhere | 51 | 55 | 59 |
  | After 3 visits | 51 | 57 | 58 |
  | After 3 visits, and every ant without a place goes home | 54 | 59 | 58 |

  Ants that keep their habit explain a good part of the gap with 9 and 27 holes, but no study that
  could be read tells after how many visits they change it.
- **Known limits:**
  - Nothing tried explains the 59 % with 3 holes.
  - With 9 holes, 8 changes of other parameters (marks, choice, recruitment, exploration), 35 runs
    each, gave 50 to 54 %.
  - With 1 hole, the feeders fill faster than in the study.
  - The exam files changed. Their results were not used, but they come from the same study.
- **Alternatives:** keeping D-39, with better scores and too many ants; fitting to the leading share.
