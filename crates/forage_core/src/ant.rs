//! A single ant.

use glam::Vec2;

use crate::behavior::wrap_angle;
use crate::memory::RouteMemory;

/// What an ant is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AntState {
    /// In the nest: unloads the food it brought, or waits to be recruited.
    Resting,
    /// Looking for food: follows trails away from the nest.
    Searching,
    /// Drinking at a food source, then bringing the food home, laying a trail.
    Carrying,
    /// Gave up searching: walks home, lays nothing.
    Homing,
}

/// Walking along a wall that stands between an ant and its goal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Detour {
    /// Side the ant first turned to: 1 left, −1 right. The wall is on the other side.
    pub side: f32,
    /// Distance to the goal, as the ant believes, when it met the wall.
    pub from: f32,
    /// Place where it met the wall, relative to the ant.
    pub start: Vec2,
    /// The ant has left the surroundings of `start`: coming back there means it
    /// went all around the wall.
    pub left_start: bool,
    /// Angle turned since the ant last touched the wall, in radians.
    pub turned: f32,
}

/// Looking for the nest around the place where the ant believed it to be.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Search {
    /// Next place to visit, relative to the ant.
    pub target: Vec2,
    /// How far from the expected place to look.
    pub radius: f32,
}

/// A food source an ant drank from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KnownFood {
    /// Its sugar content, in moles per litre.
    pub sugar: f32,
    /// Its distance to the nest, as the ant believes.
    pub distance: f32,
}

/// The way of an ant pushed out of a branch: back to the fork, then into the other branch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Push {
    /// The fork, until the ant reaches it.
    pub fork: Option<Vec2>,
    /// A place in the other branch.
    pub to: Vec2,
    /// Seconds left before the ant gives it up.
    pub left: f32,
}

/// An ant walking in the world.
#[derive(Debug, Clone, PartialEq)]
pub struct Ant {
    /// Tells this ant from the others of its simulation, dead ones included.
    pub id: u32,
    /// Position, in millimetres.
    pub position: Vec2,
    /// Heading, in radians (0 = +x, counter-clockwise).
    pub heading: f32,
    /// Current activity.
    pub state: AntState,
    /// Seconds since the ant last left the nest or a food source.
    pub elapsed: f32,
    /// Where the ant believes the nest is, relative to itself: the sum of its
    /// moves since it left (path integration), with their errors.
    pub home: Vec2,
    /// This trip, the ant explores instead of following trails.
    pub ignores_trail: bool,
    /// Source of its last load, forgotten when the ant gives up searching.
    pub food: Option<KnownFood>,
    /// This trip, the ant lays no trail.
    pub silent: bool,
    /// This trip, the ant found no place to drink at a food source: it wanders, without
    /// following nor laying any trail.
    pub(crate) turned_away: bool,
    /// Place of the last food source that it left without drinking this trip.
    pub(crate) refused: Option<Vec2>,
    /// Recent head-on contacts, fading as the ant walks.
    pub(crate) contacts: f32,
    /// Seconds left standing still after a contact.
    pub(crate) halt: f32,
    /// Seconds before the ant can meet another one.
    pub(crate) contact_rest: f32,
    /// Seconds left standing still, drinking or unloading.
    pub(crate) pause: f32,
    /// Seconds during which it still goes on the way it turned back to.
    pub(crate) turned_back: f32,
    /// The other way it was pushed to by an ant met head-on.
    pub(crate) push: Option<Push>,
    /// A place it walked through a few steps ago, following it like a rope.
    pub(crate) behind: Vec2,
    pub(crate) detour: Option<Detour>,
    pub(crate) search: Option<Search>,
    /// The way to its food source.
    pub(crate) memory: RouteMemory,
    /// Position and heading before the last step.
    pub(crate) previous: (Vec2, f32),
}

impl Ant {
    /// A searching ant at `position`, facing `heading`, that knows where `nest` is.
    pub fn new(position: Vec2, heading: f32, nest: Vec2) -> Self {
        Self {
            id: 0,
            position,
            heading,
            state: AntState::Searching,
            elapsed: 0.0,
            home: nest - position,
            ignores_trail: false,
            food: None,
            silent: false,
            turned_away: false,
            refused: None,
            contacts: 0.0,
            halt: 0.0,
            contact_rest: 0.0,
            pause: 0.0,
            turned_back: 0.0,
            push: None,
            behind: position,
            detour: None,
            search: None,
            memory: RouteMemory::default(),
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

    /// Whether the ant looks for a nest that is not where it expected it.
    pub fn is_lost(&self) -> bool {
        self.search.is_some()
    }

    /// Whether the ant is on its way to the nest.
    pub fn is_inbound(&self) -> bool {
        matches!(self.state, AntState::Carrying | AntState::Homing)
    }

    /// Whether the ant stands at a food source, drinking.
    pub fn is_drinking(&self) -> bool {
        self.state == AntState::Carrying && self.pause > 0.0
    }

    /// The remembered way from the nest to its food source, empty if it knows none.
    pub fn route(&self) -> &[Vec2] {
        self.memory.route()
    }

    /// Whether the ant is following its remembered way.
    pub fn is_following_route(&self) -> bool {
        self.memory.is_following()
    }

    /// Whether an ant met head-on is pushing it to another branch.
    pub fn is_pushed(&self) -> bool {
        self.push.is_some()
    }

    /// Whether the ant was turned away from a crowded food source on this trip.
    pub fn is_turned_away(&self) -> bool {
        self.turned_away
    }

    /// Records a move, as the ant feels it.
    pub(crate) fn integrate(&mut self, felt: Vec2) {
        self.home -= felt;
        if let Some(search) = &mut self.search {
            search.target -= felt;
        }
        if let Some(detour) = &mut self.detour {
            detour.start -= felt;
        }
    }

    /// Switches to `state` and starts a new trip.
    pub(crate) fn start(&mut self, state: AntState) {
        self.state = state;
        self.elapsed = 0.0;
        self.turned_back = 0.0;
        self.push = None;
        self.behind = self.position;
        self.detour = None;
        self.search = None;
        self.turned_away = false;
        self.refused = None;
        self.contacts = 0.0;
        self.memory.stop();
    }

    /// Like [`Ant::start`], after turning around.
    pub(crate) fn turn_back_as(&mut self, state: AntState) {
        self.start(state);
        self.heading += std::f32::consts::PI;
    }
}
