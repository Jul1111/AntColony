//! A single ant.

use glam::Vec2;

use crate::behavior::wrap_angle;
use crate::pheromone::Pheromone;

/// What an ant is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AntState {
    /// Looking for food: lays home pheromone, follows food pheromone.
    Searching,
    /// Bringing food home: lays food pheromone, follows home pheromone.
    Carrying,
    /// Gave up searching: follows home pheromone, lays nothing.
    Homing,
}

impl AntState {
    /// Pheromone this ant follows.
    pub fn follows(self) -> Pheromone {
        match self {
            Self::Searching => Pheromone::Food,
            Self::Carrying | Self::Homing => Pheromone::Home,
        }
    }

    /// Pheromone this ant lays, if any.
    pub fn lays(self) -> Option<Pheromone> {
        match self {
            Self::Searching => Some(Pheromone::Home),
            Self::Carrying => Some(Pheromone::Food),
            Self::Homing => None,
        }
    }
}

/// An ant walking in the world.
#[derive(Debug, Clone, PartialEq)]
pub struct Ant {
    /// Position, in millimetres.
    pub position: Vec2,
    /// Heading, in radians (0 = +x, counter-clockwise).
    pub heading: f32,
    /// Current activity.
    pub state: AntState,
    /// Seconds since the ant last left the nest or a food source.
    pub elapsed: f32,
    /// Position and heading before the last step.
    pub(crate) previous: (Vec2, f32),
}

impl Ant {
    /// A searching ant at `position` facing `heading`.
    pub fn new(position: Vec2, heading: f32) -> Self {
        Self {
            position,
            heading,
            state: AntState::Searching,
            elapsed: 0.0,
            previous: (position, heading),
        }
    }

    /// Position and heading at `fraction` of the last step (0 before it, 1 after
    /// it), to draw smooth moves between two steps. Turns the shorter way.
    pub fn pose_at(&self, fraction: f32) -> (Vec2, f32) {
        let (position, heading) = self.previous;
        let turn = wrap_angle(self.heading - heading);
        (
            position.lerp(self.position, fraction),
            heading + turn * fraction,
        )
    }

    /// Unit vector of the heading.
    pub fn direction(&self) -> Vec2 {
        Vec2::from_angle(self.heading)
    }

    /// Switches to `state`, resets the timer and turns around.
    pub(crate) fn turn_back_as(&mut self, state: AntState) {
        self.state = state;
        self.elapsed = 0.0;
        self.heading += std::f32::consts::PI;
    }
}
