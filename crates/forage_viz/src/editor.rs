//! Mouse editing of the world: walls, food, nest and pheromones.
//!
//! The editor turns clicks into [`SimCommand::Edit`]s; the simulation plugin applies them.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use forage_core::{Edit, Vec2};

use crate::config::{EditTool, EditorConfig};
use crate::scene::ActivePalette;
use crate::simulation::{Sim, SimCommand};
use crate::view::ViewDrag;

/// Live editor settings, initialised from `[editor]` and changed from the tool bar.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct EditorState {
    /// Selected tool.
    pub tool: EditTool,
    /// Brush radius for walls and the pheromone eraser, in world units.
    pub brush_radius: f32,
    /// Radius of a new food source, in world units.
    pub food_radius: f32,
    /// Units in a new food source.
    pub food_amount: u32,
}

impl From<EditorConfig> for EditorState {
    fn from(config: EditorConfig) -> Self {
        Self {
            tool: config.tool,
            brush_radius: config.brush_radius,
            food_radius: config.food_radius,
            food_amount: config.food_amount,
        }
    }
}

/// Set by the UI while the pointer is over it: the editor ignores the mouse meanwhile.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PointerCaptured(pub bool);

/// Mouse button pressed on the scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    /// Left button: paint, add, move.
    Primary,
    /// Right button: erase, remove.
    Secondary,
}

/// Brush stamps from `from` to `to`, spaced by half the radius so a fast stroke stays continuous.
pub fn stroke(from: Vec2, to: Vec2, radius: f32) -> Vec<Vec2> {
    let spacing = (radius / 2.0).max(f32::EPSILON);
    let steps = ((to - from).length() / spacing).ceil().max(1.0) as usize;
    (1..=steps)
        .map(|i| from.lerp(to, i as f32 / steps as f32))
        .collect()
}

/// Edits made by `button` at `point` with the current settings.
///
/// `previous` is the last point of the current drag (`None` on the first frame
/// of a press). Food and nest act once per press; brushes act along the drag.
pub fn edits_for(
    state: &EditorState,
    button: Button,
    point: Vec2,
    previous: Option<Vec2>,
) -> Vec<Edit> {
    let radius = state.brush_radius;
    let brush = |make: fn(Vec2, f32) -> Edit| -> Vec<Edit> {
        let points = match previous {
            Some(from) => stroke(from, point, radius),
            None => vec![point],
        };
        points.into_iter().map(|p| make(p, radius)).collect()
    };
    let once = |edit: Edit| {
        if previous.is_none() {
            vec![edit]
        } else {
            Vec::new()
        }
    };
    match (state.tool, button) {
        (EditTool::Walls, Button::Primary) => {
            brush(|center, radius| Edit::PaintWalls { center, radius })
        }
        (EditTool::Walls, Button::Secondary) => {
            brush(|center, radius| Edit::EraseWalls { center, radius })
        }
        (EditTool::Pheromones, _) => {
            brush(|center, radius| Edit::ErasePheromones { center, radius })
        }
        (EditTool::Food, Button::Primary) => once(Edit::AddFood {
            position: point,
            radius: state.food_radius,
            amount: state.food_amount,
        }),
        (EditTool::Food, Button::Secondary) => once(Edit::RemoveFood { position: point }),
        (EditTool::Nest, Button::Primary) => once(Edit::MoveNest { position: point }),
        (EditTool::Nest, Button::Secondary) => Vec::new(),
    }
}

/// Mouse editing on the scene, with a preview of the brush under the cursor.
///
/// Requires the `EditorConfig` and [`ActivePalette`] resources.
pub struct EditorPlugin;

impl Plugin for EditorPlugin {
    fn build(&self, app: &mut App) {
        let config = *app
            .world()
            .get_resource::<EditorConfig>()
            .expect("EditorPlugin needs the EditorConfig resource");
        app.insert_resource(EditorState::from(config))
            .init_resource::<PointerCaptured>()
            .init_resource::<ViewDrag>()
            .add_systems(Update, (edit_with_mouse, draw_preview));
    }
}

/// Whether the pointer is free for editing: not over the HUD, not moving the view.
#[derive(bevy::ecs::system::SystemParam)]
struct PointerFree<'w> {
    captured: Res<'w, PointerCaptured>,
    drag: Res<'w, ViewDrag>,
}

impl PointerFree<'_> {
    /// The pan key is held or the view is being dragged.
    fn dragging_view(&self) -> bool {
        self.drag.key_held || self.drag.panning
    }
}

/// World position under the cursor, if the cursor is over the window.
fn cursor_world(window: &Window, camera: &Camera, transform: &GlobalTransform) -> Option<Vec2> {
    let cursor = window.cursor_position()?;
    camera.viewport_to_world_2d(transform, cursor).ok()
}

fn edit_with_mouse(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform)>,
    mouse: Res<ButtonInput<MouseButton>>,
    pointer: PointerFree,
    state: Res<EditorState>,
    mut last: Local<Option<Vec2>>,
    mut commands: MessageWriter<SimCommand>,
) {
    // The pan key turns the left button into a view drag.
    if pointer.dragging_view() {
        *last = None;
        return;
    }
    let button = if mouse.pressed(MouseButton::Left) {
        Button::Primary
    } else if mouse.pressed(MouseButton::Right) {
        Button::Secondary
    } else {
        *last = None;
        return;
    };
    // A press that started on the HUD must not paint once the pointer leaves it.
    let pressed_now = mouse.any_just_pressed([MouseButton::Left, MouseButton::Right]);
    if pointer.captured.0 || (last.is_none() && !pressed_now) {
        *last = None;
        return;
    }
    let (camera, transform) = *camera;
    let Some(point) = cursor_world(&window, camera, transform) else {
        return;
    };
    for edit in edits_for(&state, button, point, *last) {
        commands.write(SimCommand::Edit(edit));
    }
    *last = Some(point);
}

fn draw_preview(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform)>,
    pointer: PointerFree,
    state: Res<EditorState>,
    sim: Res<Sim>,
    palette: Res<ActivePalette>,
    mut gizmos: Gizmos,
) {
    if pointer.captured.0 || pointer.dragging_view() {
        return;
    }
    let (camera, transform) = *camera;
    let Some(point) = cursor_world(&window, camera, transform) else {
        return;
    };
    let radius = match state.tool {
        EditTool::Walls | EditTool::Pheromones => state.brush_radius,
        EditTool::Food => state.food_radius,
        EditTool::Nest => sim.world().nest.radius,
    };
    gizmos.circle_2d(
        Isometry2d::from_translation(point),
        radius,
        Color::from(palette.palette.accent),
    );
}
