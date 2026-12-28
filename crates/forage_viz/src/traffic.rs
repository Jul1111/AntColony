//! Where ants walked since the start of the run: how many times they entered each cell.

use bevy::prelude::*;
use forage_core::{Ant, AntState, Grid};

use crate::config::KeysConfig;
use crate::input::KeyboardCaptured;
use crate::notify::Notification;
use crate::simulation::{CommandSet, MapChanged, RunResumed, Sim, StepSet};

/// What is drawn on the ground.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum GroundLayer {
    /// The pheromones that ants lay.
    #[default]
    Trail,
    /// How many ants walked there.
    Traffic,
    /// The bare ground.
    Nothing,
}

impl GroundLayer {
    /// Every layer, in the order of the shortcut.
    pub const ALL: [Self; 3] = [Self::Trail, Self::Traffic, Self::Nothing];

    /// Its name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Trail => "Trail",
            Self::Traffic => "Traffic",
            Self::Nothing => "Nothing",
        }
    }

    /// What it shows.
    pub fn hint(self) -> &'static str {
        match self {
            Self::Trail => "Pheromones: what ants smell now",
            Self::Traffic => "Where ants walked since the start",
            Self::Nothing => "The bare ground",
        }
    }

    /// The one that the shortcut shows after it.
    pub fn next(self) -> Self {
        match self {
            Self::Trail => Self::Traffic,
            Self::Traffic => Self::Nothing,
            Self::Nothing => Self::Trail,
        }
    }
}

/// The counts of one run.
#[derive(Debug, Clone)]
struct Run {
    entered: Grid<u32>,
    most: u32,
    /// Time of the last step counted.
    time: f64,
}

impl Run {
    fn new(sim: &Sim) -> Self {
        let trail = sim.trail().grid();
        Self {
            entered: Grid::covering(sim.world().size(), trail.cell_size(), 0),
            most: 0,
            time: 0.0,
        }
    }

    /// Counts the ants that the last step brought to another cell.
    fn count(&mut self, ants: &[Ant]) {
        for ant in ants.iter().filter(|ant| ant.state != AntState::Resting) {
            let cell = self.entered.cell_at(ant.position);
            if cell == self.entered.cell_at(ant.pose_at(0.0).0) {
                continue;
            }
            if let Some((x, y)) = cell {
                let entered = self.entered.get_mut(x, y);
                *entered = entered.saturating_add(1);
                self.most = self.most.max(*entered);
            }
        }
    }
}

/// How many times ants entered each cell of the trail grid since the start of the run.
#[derive(Resource, Debug)]
pub struct Traffic {
    current: Run,
    /// The run that the last restart ended.
    former: Option<Run>,
}

impl Traffic {
    /// Entries in each cell.
    pub fn entered(&self) -> &Grid<u32> {
        &self.current.entered
    }

    /// Entries in the busiest cell.
    pub fn most(&self) -> u32 {
        self.current.most
    }
}

/// Counts the [`Traffic`], and switches the [`GroundLayer`] with its key.
///
/// Requires the [`Sim`] and [`KeysConfig`] resources.
pub struct TrafficPlugin;

impl Plugin for TrafficPlugin {
    fn build(&self, app: &mut App) {
        let sim = app
            .world()
            .get_resource::<Sim>()
            .expect("TrafficPlugin needs the Sim resource");
        let traffic = Traffic {
            current: Run::new(sim),
            former: None,
        };
        app.insert_resource(traffic)
            .init_resource::<GroundLayer>()
            .init_resource::<KeyboardCaptured>()
            .add_message::<Notification>()
            .add_message::<MapChanged>()
            .add_message::<RunResumed>()
            .add_systems(FixedUpdate, count.after(StepSet))
            // Also a step asked while paused, and a restart.
            .add_systems(Update, (follow_runs, count).chain().after(CommandSet))
            .add_systems(Update, switch_layer);
    }
}

/// Starts again with a new run or map, and goes back to the run that is resumed.
fn follow_runs(
    sim: Res<Sim>,
    mut changed: MessageReader<MapChanged>,
    mut resumed: MessageReader<RunResumed>,
    mut traffic: ResMut<Traffic>,
) {
    if changed.read().count() > 0 {
        traffic.current = Run::new(&sim);
        traffic.former = None;
        resumed.clear();
        return;
    }
    let restarted = sim.time() < traffic.current.time;
    if resumed.read().count() > 0 {
        if let Some(former) = traffic.former.take() {
            traffic.current = former;
        }
    } else if restarted {
        let ended = std::mem::replace(&mut traffic.current, Run::new(&sim));
        // Two restarts in a row: the first run is the one to get back.
        traffic.former.get_or_insert(ended);
    }
}

fn count(sim: Res<Sim>, mut traffic: ResMut<Traffic>) {
    if sim.time() > traffic.current.time {
        traffic.current.time = sim.time();
        traffic.current.count(sim.ants());
    }
}

fn switch_layer(
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeysConfig>,
    captured: Res<KeyboardCaptured>,
    mut layer: ResMut<GroundLayer>,
    mut notifications: MessageWriter<Notification>,
) {
    if !captured.0 && keys.just_pressed(bindings.ground_layer) {
        *layer = layer.next();
        let text = format!("{}: {}", layer.name(), layer.hint());
        notifications.write(Notification::info(text));
    }
}
