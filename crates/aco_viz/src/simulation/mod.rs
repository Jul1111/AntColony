//! Drives the colony: clock, phases and commands.

mod messages;
mod state;

pub use messages::{SimCommand, SimEvent};
pub use state::{SimPhase, Simulation, StepProgress};

use aco_core::StepOutcome;
use bevy::prelude::*;

use crate::config::{ColonySettings, InstanceSettings, SimulationConfig};

/// System sets of the simulation, so other plugins can order against them.
#[derive(Debug, Clone, PartialEq, Eq, Hash, SystemSet)]
pub enum SimSet {
    /// Applies incoming [`SimCommand`]s.
    Commands,
    /// Advances the colony.
    Advance,
}

/// Owns the [`Simulation`] resource and advances it over time.
pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        let start_paused = app.world().resource::<SimulationConfig>().start_paused;
        app.add_message::<SimCommand>()
            .add_message::<SimEvent>()
            .insert_state(if start_paused {
                SimPhase::Paused
            } else {
                SimPhase::Running
            })
            .init_resource::<StepProgress>()
            .configure_sets(Update, (SimSet::Commands, SimSet::Advance).chain())
            .add_systems(PreStartup, init_simulation)
            .add_systems(Update, handle_commands.in_set(SimSet::Commands))
            .add_systems(
                Update,
                advance
                    .in_set(SimSet::Advance)
                    .run_if(in_state(SimPhase::Running)),
            );
    }
}

fn init_simulation(
    mut commands: Commands,
    instance: Res<InstanceSettings>,
    colony: Res<ColonySettings>,
    config: Res<SimulationConfig>,
) {
    // The configuration was validated at load time, so this cannot fail.
    let simulation = Simulation::new(
        instance.0.clone(),
        colony.0.clone(),
        config.steps_per_second,
    )
    .expect("validated configuration builds a colony");
    commands.insert_resource(simulation);
}

fn handle_commands(
    mut commands: MessageReader<SimCommand>,
    mut events: MessageWriter<SimEvent>,
    mut simulation: ResMut<Simulation>,
    mut progress: ResMut<StepProgress>,
    phase: Res<State<SimPhase>>,
    mut next_phase: ResMut<NextState<SimPhase>>,
    config: Res<SimulationConfig>,
) {
    for command in commands.read() {
        match command {
            SimCommand::Play => {
                if *phase.get() == SimPhase::Paused {
                    next_phase.set(SimPhase::Running);
                }
            }
            SimCommand::Pause => {
                if *phase.get() == SimPhase::Running {
                    next_phase.set(SimPhase::Paused);
                }
            }
            SimCommand::TogglePause => match phase.get() {
                SimPhase::Paused => next_phase.set(SimPhase::Running),
                SimPhase::Running => next_phase.set(SimPhase::Paused),
                SimPhase::Finished => {}
            },
            SimCommand::Step => {
                if *phase.get() == SimPhase::Paused {
                    run_step(&mut simulation, &mut events, &mut next_phase, &config);
                    // Show the move completed: nothing animates while paused.
                    progress.0 = 1.0;
                }
            }
            SimCommand::Reset => {
                simulation.reset();
                progress.0 = 0.0;
                restart_phase(phase.get(), &mut next_phase);
                events.write(SimEvent::Reset);
            }
            SimCommand::NewInstance => {
                let result = simulation.new_instance();
                report_new_cities(
                    result,
                    &mut progress,
                    phase.get(),
                    &mut next_phase,
                    &mut events,
                );
            }
            SimCommand::SetLayout(layout) => {
                let result = simulation.set_layout(layout.clone());
                report_new_cities(
                    result,
                    &mut progress,
                    phase.get(),
                    &mut next_phase,
                    &mut events,
                );
            }
            SimCommand::SetParams(params) => {
                if let Err(error) = simulation.colony_mut().update_params(params.clone()) {
                    events.write(SimEvent::CommandRejected(error.to_string()));
                }
            }
            SimCommand::SetSpeed(speed) => simulation.set_speed(*speed),
        }
    }
}

/// Restarts the display after new cities were generated, or reports the failure.
fn report_new_cities(
    result: aco_core::AcoResult<()>,
    progress: &mut StepProgress,
    phase: &SimPhase,
    next_phase: &mut NextState<SimPhase>,
    events: &mut MessageWriter<SimEvent>,
) {
    match result {
        Ok(()) => {
            progress.0 = 0.0;
            restart_phase(phase, next_phase);
            events.write(SimEvent::InstanceChanged);
        }
        Err(error) => {
            events.write(SimEvent::CommandRejected(error.to_string()));
        }
    }
}

/// After a reset or new instance, a finished run becomes paused again.
fn restart_phase(phase: &SimPhase, next_phase: &mut NextState<SimPhase>) {
    if *phase == SimPhase::Finished {
        next_phase.set(SimPhase::Paused);
    }
}

fn advance(
    time: Res<Time>,
    config: Res<SimulationConfig>,
    mut simulation: ResMut<Simulation>,
    mut progress: ResMut<StepProgress>,
    mut events: MessageWriter<SimEvent>,
    mut next_phase: ResMut<NextState<SimPhase>>,
) {
    let due = simulation.advance_clock(time.delta_secs_f64(), config.max_steps_per_frame);
    for _ in 0..due {
        if run_step(&mut simulation, &mut events, &mut next_phase, &config) {
            break;
        }
    }
    progress.0 = simulation.clock_fraction();
}

/// Runs one step and reports it. Returns `true` when the run just finished.
fn run_step(
    simulation: &mut Simulation,
    events: &mut MessageWriter<SimEvent>,
    next_phase: &mut NextState<SimPhase>,
    config: &SimulationConfig,
) -> bool {
    let StepOutcome::IterationCompleted(report) = simulation.colony_mut().step() else {
        return false;
    };
    events.write(SimEvent::IterationCompleted(report.stats));
    let finished = config
        .max_iterations
        .is_some_and(|max| report.stats.iteration >= max);
    if finished {
        next_phase.set(SimPhase::Finished);
    }
    finished
}
