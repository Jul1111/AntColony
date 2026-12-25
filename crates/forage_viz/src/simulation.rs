//! Runs the foraging simulation on Bevy's fixed timestep.
//!
//! One `FixedUpdate` run = one simulation tick of `1 / ticks_per_second` seconds.
//! Pausing and speeding up go through `Time<Virtual>`, which drives `Time<Fixed>`.

use bevy::prelude::*;
use forage_core::Simulation;

use crate::config::{AppConfig, SimulationConfig};
use crate::{maps, StartupError};

/// The running simulation.
#[derive(Resource, Debug, Deref, DerefMut)]
pub struct Sim(pub Simulation);

impl Sim {
    /// Builds the simulation described by the configuration (map, grid, parameters, seed).
    pub fn from_config(config: &AppConfig) -> Result<Self, StartupError> {
        let map = maps::load(&config.simulation.map)?;
        let simulation = Simulation::new(
            map,
            config.world.cell_size,
            config.forage_params(),
            config.simulation.seed,
        )?;
        Ok(Self(simulation))
    }
}

/// Steps [`Sim`] at `[simulation] ticks_per_second`.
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
            .add_systems(Startup, apply_start_paused)
            .add_systems(FixedUpdate, step);
    }
}

fn apply_start_paused(config: Res<SimulationConfig>, mut time: ResMut<Time<Virtual>>) {
    if config.start_paused {
        time.pause();
    }
}

fn step(mut sim: ResMut<Sim>, time: Res<Time<Fixed>>) {
    sim.step(time.delta_secs());
}
