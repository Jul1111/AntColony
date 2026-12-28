//! Runs the foraging simulation on Bevy's fixed timestep.
//!
//! One `FixedUpdate` run = one simulation tick of `1 / ticks_per_second` seconds.
//! Pausing and speeding up go through `Time<Virtual>`, which drives `Time<Fixed>`.
//!
//! Other plugins never change the simulation directly: they send [`SimCommand`]s.

use std::time::Duration;

use bevy::prelude::*;
use forage_core::{Edit, ForageParams, Map, PastRun, Simulation};

use crate::config::{AppConfig, SimulationConfig, WorldConfig};
use crate::notify::{Action, Notification};
use crate::{maps, units, StartupError};

/// The running simulation.
#[derive(Resource, Debug, Deref, DerefMut)]
pub struct Sim(pub Simulation);

impl Sim {
    /// Builds the simulation described by the configuration (map, grid, parameters, seed).
    pub fn from_config(config: &AppConfig) -> Result<Self, StartupError> {
        let map = maps::load(&config.simulation.map)?;
        maps::check_size(&map, config.world.cell_size, &config.render)?;
        let mut simulation = Simulation::new(
            map,
            config.world.cell_size,
            config.forage_params(),
            config.simulation.seed,
        )?;
        simulation.set_undo_depth(config.editor.undo_steps);
        Ok(Self(simulation))
    }
}

/// The run that the last restart ended, until the map changes or the HUD stops offering
/// to go on with it.
#[derive(Resource, Debug, Default)]
pub struct PreviousRun(pub Option<PastRun>);

/// Sent after a run ended by a restart goes on.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunResumed;

/// A request to change the simulation or its clock.
#[derive(Message, Debug, Clone, PartialEq)]
pub enum SimCommand {
    /// Pause when running, resume when paused.
    TogglePause,
    /// Pause (`true`) or resume (`false`).
    SetPaused(bool),
    /// Advance one tick (only while paused).
    Step,
    /// Start from the beginning, with the same seed.
    Start,
    /// The same during a run, which [`SimCommand::ResumeRun`] can bring back.
    Reset,
    /// Restart with a new random seed; [`SimCommand::ResumeRun`] works too.
    NewSeed,
    /// Go on with the run that the last restart ended.
    ResumeRun,
    /// Set the speed multiplier of the simulation clock.
    SetSpeed(f64),
    /// Apply new behaviour parameters.
    SetParams(ForageParams),
    /// Change the world (walls, food, nest, pheromones).
    Edit(Edit),
    /// The next edits are undone together (sent when a mouse button goes down).
    BeginUndoStep,
    /// Undo the last step of map edits.
    Undo,
    /// Apply the last undone step again.
    Redo,
    /// The edited map was written to a file, under this name.
    MarkSaved(String),
    /// Drop the edits made since the map was loaded or saved, and restart.
    RevertMap,
    /// Replace the map, keeping the current parameters. The map must build
    /// with `[world] cell_size` (the maps plugin checks it before sending).
    LoadMap(Map),
}

/// Sent after the simulation switched to another map.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapChanged;

/// Applies the [`SimCommand`]s. Systems that tell a restart by the time going back run
/// after it: at high speed, the next frame can already be later than the former run.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct CommandSet;

/// Steps [`Sim`] at `[simulation] ticks_per_second` and applies [`SimCommand`]s.
///
/// Requires the [`Sim`] and [`SimulationConfig`] resources.
pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        let ticks_per_second = app
            .world()
            .get_resource::<SimulationConfig>()
            .expect("SimulationPlugin needs the SimulationConfig resource")
            .ticks_per_second;
        app.insert_resource(Time::<Fixed>::from_hz(ticks_per_second))
            .add_message::<SimCommand>()
            .add_message::<MapChanged>()
            .add_message::<RunResumed>()
            .init_resource::<PreviousRun>()
            .add_message::<Notification>()
            .add_systems(Startup, apply_start_settings)
            .add_systems(FixedUpdate, step)
            .add_systems(Update, apply_commands.in_set(CommandSet));
    }
}

fn apply_start_settings(config: Res<SimulationConfig>, mut time: ResMut<Time<Virtual>>) {
    set_speed(&mut time, &config, config.speed);
    if config.start_paused {
        time.pause();
    }
}

/// Bevy caps the simulated time of a frame after applying the speed: the cap
/// follows the speed, or fast speeds would never be reached.
fn set_speed(time: &mut Time<Virtual>, config: &SimulationConfig, speed: f64) {
    time.set_relative_speed_f64(speed);
    time.set_max_delta(Duration::from_secs_f64(config.max_frame_time * speed));
}

/// What applying a command can send.
#[derive(bevy::ecs::system::SystemParam)]
struct Outbox<'w> {
    changed: MessageWriter<'w, MapChanged>,
    resumed: MessageWriter<'w, RunResumed>,
    previous: ResMut<'w, PreviousRun>,
    notifications: MessageWriter<'w, Notification>,
}

impl Outbox<'_> {
    /// Keeps `run`, and shows `text` with a button to go on with it.
    fn offer(&mut self, run: PastRun, text: String) {
        // Two restarts in a row: the first run is the one to get back.
        self.previous.0.get_or_insert(run);
        let notification = Notification::info(text).with(Action::ResumeRun);
        self.notifications.write(notification);
    }
}

fn apply_commands(
    mut commands: MessageReader<SimCommand>,
    mut sim: ResMut<Sim>,
    mut time: ResMut<Time<Virtual>>,
    fixed: Res<Time<Fixed>>,
    config: Res<SimulationConfig>,
    world: Res<WorldConfig>,
    mut out: Outbox,
) {
    for command in commands.read() {
        match command {
            SimCommand::TogglePause if time.is_paused() => time.unpause(),
            SimCommand::TogglePause => time.pause(),
            SimCommand::SetPaused(true) => time.pause(),
            SimCommand::SetPaused(false) => time.unpause(),
            SimCommand::Step => {
                if time.is_paused() {
                    let dt = fixed.timestep().as_secs_f32();
                    advance(&mut sim, dt, &mut out.notifications);
                }
            }
            SimCommand::Start => {
                sim.reset();
                out.previous.0 = None;
            }
            SimCommand::Reset => {
                let run = sim.set_aside();
                out.offer(run, "Restarted".into());
            }
            SimCommand::NewSeed => {
                let run = sim.set_aside();
                sim.reset_with_seed(None);
                let text = format!("New seed: {}", sim.seed());
                out.offer(run, text);
            }
            SimCommand::ResumeRun => {
                if let Some(run) = out.previous.0.take() {
                    sim.resume(run);
                    out.resumed.write(RunResumed);
                }
            }
            SimCommand::SetSpeed(speed) => set_speed(&mut time, &config, *speed),
            SimCommand::SetParams(params) => {
                if let Err(error) = sim.set_params(params.clone()) {
                    let text = format!("Parameters rejected: {error}");
                    out.notifications.write(Notification::error(text));
                }
            }
            SimCommand::Edit(edit) => {
                out.previous.0 = None;
                if let Err(error) = sim.apply(*edit) {
                    out.notifications.write(Notification::error(error));
                }
            }
            SimCommand::BeginUndoStep => sim.begin_undo_step(),
            SimCommand::Undo => {
                out.previous.0 = None;
                sim.undo();
            }
            SimCommand::Redo => {
                out.previous.0 = None;
                sim.redo();
            }
            SimCommand::MarkSaved(name) => sim.mark_saved(name.as_str()),
            SimCommand::RevertMap => {
                out.previous.0 = None;
                sim.revert_map();
            }
            SimCommand::LoadMap(map) => {
                let params = sim.params().clone();
                match Simulation::new(map.clone(), world.cell_size, params, config.seed) {
                    Ok(mut simulation) => {
                        simulation.set_undo_depth(sim.undo_depth());
                        sim.0 = simulation;
                        out.previous.0 = None;
                        out.changed.write(MapChanged);
                    }
                    Err(error) => {
                        let text = format!("Cannot load map `{}`: {error}", map.name);
                        out.notifications.write(Notification::error(text));
                    }
                }
            }
        }
    }
}

fn step(
    mut sim: ResMut<Sim>,
    time: Res<Time<Fixed>>,
    mut notifications: MessageWriter<Notification>,
) {
    advance(&mut sim, time.delta_secs(), &mut notifications);
}

/// One step of the simulation; tells when ants take the last food.
fn advance(sim: &mut Sim, dt: f32, notifications: &mut MessageWriter<Notification>) {
    let had_food = sim.world().food_remaining() > 0;
    sim.step(dt);
    if had_food && sim.world().food_remaining() == 0 {
        let text = format!("No food left after {}", units::clock(sim.time()));
        notifications.write(Notification::info(text));
    }
}
