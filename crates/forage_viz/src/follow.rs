//! Following one ant: a click picks it, the view stays on it, and its way is drawn.

use std::collections::VecDeque;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use forage_core::{Ant, AntState, Simulation};

use crate::config::{EditTool, FollowConfig, RenderConfig};
use crate::editor::{cursor_world, EditorState, PointerCaptured};
use crate::notify::Notification;
use crate::scene::{ActivePalette, MainCamera};
use crate::simulation::{CommandSet, Sim};
use crate::view::{clamp_center, CameraView, ViewDrag};

/// The ant being followed, if any.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct Followed {
    /// The `id` of the ant.
    pub ant: Option<u32>,
    /// Whether the view stays on it: moving the view by hand lets it go.
    pub in_view: bool,
    /// Where it walked since it left the nest, oldest first.
    path: VecDeque<Vec2>,
    /// Simulated time and deaths at the last update.
    seen: (f64, u64),
}

/// What became of the ant since the last update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fate {
    /// Nothing special, or no ant is followed.
    Fine,
    /// It died.
    Died,
    /// The run was restarted, or there are fewer ants.
    Gone,
}

impl Followed {
    /// Starts to follow the ant whose id is `ant`.
    pub fn pick(&mut self, ant: u32, sim: &Simulation) {
        *self = Self {
            ant: Some(ant),
            in_view: true,
            path: VecDeque::new(),
            seen: (sim.time(), sim.stats().died),
        };
    }

    /// Stops following.
    pub fn let_go(&mut self) {
        *self = Self::default();
    }

    /// The ant in `sim`.
    pub fn find<'s>(&self, sim: &'s Simulation) -> Option<&'s Ant> {
        let id = self.ant?;
        sim.ants().iter().find(|ant| ant.id == id)
    }

    /// Where it walked since it left the nest, oldest first.
    pub fn path(&self) -> impl ExactSizeIterator<Item = Vec2> + '_ {
        self.path.iter().copied()
    }

    /// Records where the ant is now. An ant that is no longer there is let go.
    pub fn update(&mut self, sim: &Simulation, config: &FollowConfig) -> Fate {
        if self.ant.is_none() {
            return Fate::Fine;
        }
        let (time, died) = self.seen;
        let now = (sim.time(), sim.stats().died);
        // Ids start again with the run.
        if now.0 < time {
            self.let_go();
            return Fate::Gone;
        }
        let Some(ant) = self.find(sim) else {
            self.let_go();
            return if now.1 > died { Fate::Died } else { Fate::Gone };
        };
        let (position, resting) = (ant.position, ant.state == AntState::Resting);
        self.seen = now;
        if resting {
            self.path.clear();
        } else if self
            .path
            .back()
            .is_none_or(|last| last.distance(position) >= config.path_step)
        {
            self.path.push_back(position);
            while self.path.len() > config.path_points {
                self.path.pop_front();
            }
        }
        Fate::Fine
    }
}

/// The ant out of the nest nearest to `point`, at most `reach` away.
pub fn nearest(sim: &Simulation, point: Vec2, reach: f32) -> Option<&Ant> {
    sim.ants()
        .iter()
        .filter(|ant| ant.state != AntState::Resting)
        .map(|ant| (ant, ant.position.distance(point)))
        .filter(|&(_, distance)| distance <= reach)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(ant, _)| ant)
}

/// What the ant is doing, in a few words.
pub fn activity(ant: &Ant) -> &'static str {
    if ant.is_drinking() {
        return "Drinking";
    }
    if ant.is_pushed() {
        return "Pushed to the other branch";
    }
    match ant.state {
        AntState::Resting => "In the nest",
        AntState::Carrying => "Bringing food home",
        AntState::Homing => "Going home empty",
        AntState::Searching if ant.is_turned_away() => "Looking for a free place",
        AntState::Searching if ant.food.is_some() => "Going back to its food",
        AntState::Searching => "Looking for food",
    }
}

/// Follows an ant picked with the mouse.
///
/// Requires the `FollowConfig` and `RenderConfig` resources, `Sim`, `CameraView`,
/// `EditorState` and [`ActivePalette`].
pub struct FollowPlugin;

impl Plugin for FollowPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Followed>()
            .add_message::<Notification>()
            .add_systems(Startup, thicken)
            .add_systems(
                Update,
                (pick, watch, keep_in_view, draw).chain().after(CommandSet),
            );
    }
}

/// Sets the width of the ring and of the way.
fn thicken(config: Res<FollowConfig>, gizmos: Option<ResMut<GizmoConfigStore>>) {
    if let Some(mut gizmos) = gizmos {
        gizmos.config_mut::<DefaultGizmoConfigGroup>().0.line.width = config.line_width;
    }
}

/// Millimetres of a logical pixel.
fn scale(projection: &Projection) -> f32 {
    match projection {
        Projection::Orthographic(ortho) => ortho.scale,
        _ => 1.0,
    }
}

/// Where the pointer looks for an ant.
#[derive(bevy::ecs::system::SystemParam)]
struct Aim<'w, 's> {
    window: Single<'w, 's, &'static Window, With<PrimaryWindow>>,
    camera: Single<
        'w,
        's,
        (
            &'static Camera,
            &'static GlobalTransform,
            &'static Projection,
        ),
        With<MainCamera>,
    >,
    captured: Res<'w, PointerCaptured>,
    drag: Res<'w, ViewDrag>,
    state: Res<'w, EditorState>,
    config: Res<'w, FollowConfig>,
}

impl Aim<'_, '_> {
    /// The place under the pointer and the reach around it, with the tool selected.
    fn at(&self) -> Option<(Vec2, f32)> {
        let busy = self.captured.0 || self.drag.key_held || self.drag.panning;
        if busy || self.state.tool != EditTool::Follow {
            return None;
        }
        let (camera, transform, projection) = *self.camera;
        let point = cursor_world(&self.window, camera, transform)?;
        Some((point, self.config.reach * scale(projection)))
    }
}

/// A click picks an ant, or lets it go when there is none.
fn pick(
    aim: Aim,
    mouse: Res<ButtonInput<MouseButton>>,
    sim: Res<Sim>,
    mut view: ResMut<CameraView>,
    mut followed: ResMut<Followed>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let Some((point, reach)) = aim.at() else {
        return;
    };
    match nearest(&sim, point, reach) {
        Some(ant) => {
            followed.pick(ant.id, &sim);
            view.target_zoom = view.target_zoom.max(aim.config.zoom);
        }
        None => followed.let_go(),
    }
}

fn watch(
    sim: Res<Sim>,
    config: Res<FollowConfig>,
    mut followed: ResMut<Followed>,
    mut notifications: MessageWriter<Notification>,
) {
    if followed.ant.is_some() && followed.update(&sim, &config) == Fate::Died {
        notifications.write(Notification::info("The ant you were following died"));
    }
}

fn keep_in_view(
    sim: Res<Sim>,
    drag: Res<ViewDrag>,
    mut view: ResMut<CameraView>,
    mut followed: ResMut<Followed>,
) {
    if !followed.in_view {
        return;
    }
    if drag.panning {
        followed.in_view = false;
        return;
    }
    if let Some(ant) = followed.find(&sim) {
        let center = clamp_center(ant.position, view.target_zoom, sim.world().size());
        if view.target_center != center {
            view.target_center = center;
        }
    }
}

/// Draws the way of the ant and a ring around it, and around the one a click would pick.
fn draw(
    aim: Aim,
    sim: Res<Sim>,
    followed: Res<Followed>,
    render: Res<RenderConfig>,
    palette: Res<ActivePalette>,
    steps: Res<Time<Fixed>>,
    mut gizmos: Gizmos,
) {
    let color: Color = palette.palette.accent.into();
    let fraction = steps.overstep_fraction();
    let mut ring = |ant: &Ant, color: Color| {
        let center = Isometry2d::from_translation(ant.pose_at(fraction).0);
        gizmos.circle_2d(center, render.ant_length, color);
    };
    let picked = followed.find(&sim).filter(|a| a.state != AntState::Resting);
    if let Some(ant) = picked {
        // In the color of the ants: the accent would vanish on a trail.
        ring(ant, palette.palette.ants.into());
    }
    if let Some(ant) = aim
        .at()
        .and_then(|(point, reach)| nearest(&sim, point, reach))
    {
        if picked.is_none_or(|p| p.id != ant.id) {
            ring(ant, color.with_alpha(aim.config.hover_opacity));
        }
    }
    if let Some(ant) = picked {
        let now = ant.pose_at(fraction).0;
        gizmos.linestrip_2d(followed.path().chain([now]), color);
    }
}
