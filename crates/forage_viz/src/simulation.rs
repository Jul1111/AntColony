//! Runs the foraging simulation on Bevy's fixed timestep.
//!
//! One `FixedUpdate` run = one simulation tick of `1 / ticks_per_second` seconds.
//! Pausing and speeding up go through `Time<Virtual>`, which drives `Time<Fixed>`.
//!
//! Other plugins never change the simulation directly: they send [`SimCommand`]s.

use std::time::Duration;

use bevy::prelude::*;
use forage_core::{Edit, ForageParams, Map, Simulation};

use crate::config::{AppConfig, SimulationConfig, WorldConfig};
use crate::notify::Notification;
use crate::{maps, StartupError};

/// The running simulation.
#[derive(Resource, Debug, Deref, DerefMut)]
pub struct Sim(pub Simulation);

impl Sim {
    /// Builds the simulation described by the configuration (map, grid, parameters, seed).
    pub fn from_config(config: &AppConfig) -> Result<Self, StartupError> {
        let map = maps::load(&config.simulation.map)?;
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

/// A request to change the simulation or its clock.
#[derive(Message, Debug, Clone, PartialEq)]
pub enum SimCommand {
    /// Pause when running, resume when paused.
    TogglePause,
    /// Pause (`true`) or resume (`false`).
    SetPaused(bool),
    /// Advance one tick (only while paused).
    Step,
    /// Restart with the same seed.
    Reset,
    /// Restart with a new random seed.
    NewSeed,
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
    /// The edited map was written to a file.
    MarkSaved,
    /// Drop every edit and restart from the original map.
    RevertMap,
    /// Replace the map, keeping the current parameters. The map must build
    /// with `[world] cell_size` (the maps plugin checks it before sending).
    LoadMap(Map),
}

/// Sent after the simulation switched to another map.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapChanged;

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
            .add_message::<Notification>()
            .add_systems(Startup, apply_start_settings)
            .add_systems(FixedUpdate, step)
            .add_systems(Update, apply_commands);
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
    notifications: MessageWriter<'w, Notification>,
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
                    sim.step(dt);
                }
            }
            SimCommand::Reset => sim.reset(),
            SimCommand::NewSeed => {
                sim.reset_with_seed(None);
                let text = format!("New seed: {}", sim.seed());
                out.notifications.write(Notification::info(text));
            }
            SimCommand::SetSpeed(speed) => set_speed(&mut time, &config, *speed),
            SimCommand::SetParams(params) => {
                if let Err(error) = sim.set_params(params.clone()) {
                    let text = format!("Parameters rejected: {error}");
                    out.notifications.write(Notification::error(text));
                }
            }
            SimCommand::Edit(edit) => {
                if let Err(error) = sim.apply(*edit) {
                    out.notifications.write(Notification::error(error));
                }
            }
            SimCommand::BeginUndoStep => sim.begin_undo_step(),
            SimCommand::Undo => {
                sim.undo();
            }
            SimCommand::Redo => {
                sim.redo();
            }
            SimCommand::MarkSaved => sim.mark_saved(),
            SimCommand::RevertMap => sim.revert_map(),
            SimCommand::LoadMap(map) => {
                let params = sim.params().clone();
                match Simulation::new(map.clone(), world.cell_size, params, config.seed) {
                    Ok(mut simulation) => {
                        simulation.set_undo_depth(sim.undo_depth());
                        sim.0 = simulation;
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

fn step(mut sim: ResMut<Sim>, time: Res<Time<Fixed>>) {
    sim.step(time.delta_secs());
}
