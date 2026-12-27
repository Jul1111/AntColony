//! Mouse editing of the world: walls, food, nest and pheromones.
//!
//! The editor turns clicks into [`SimCommand::Edit`]s; the simulation plugin applies them.

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use forage_core::{Edit, Vec2};

use crate::capture::{CaptureSet, Capturing};
use crate::config::{CameraConfig, EditTool, EditorConfig, KeysConfig, Theme, UiConfig};
use crate::input::{wheel_lines, KeyboardCaptured};
use crate::scene::{ActivePalette, MainCamera};
use crate::simulation::{Sim, SimCommand};
use crate::view::ViewDrag;

/// Live editor settings, initialised from `[editor]` and changed from the tool bar.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct EditorState {
    /// Selected tool.
    pub tool: EditTool,
    /// Brush radius for walls and the pheromone eraser, in millimetres.
    pub brush_radius: f32,
    /// Radius of a new food source, in millimetres.
    pub food_radius: f32,
    /// Units in a new food source.
    pub food_amount: u32,
    /// Sugar content of a new food source, in moles per litre.
    pub food_sugar: f32,
}

impl From<EditorConfig> for EditorState {
    fn from(config: EditorConfig) -> Self {
        Self {
            tool: config.tool,
            brush_radius: config.brush_radius,
            food_radius: config.food_radius,
            food_amount: config.food_amount,
            food_sugar: config.food_sugar,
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
            sugar: state.food_sugar,
            places: None,
        }),
        (EditTool::Food, Button::Secondary) => once(Edit::RemoveFood { position: point }),
        (EditTool::Nest, Button::Primary) => once(Edit::MoveNest { position: point }),
        (EditTool::Nest, Button::Secondary) | (EditTool::Follow, _) => Vec::new(),
    }
}

/// Mouse editing on the scene, with a preview of the brush under the cursor.
///
/// Requires the `EditorConfig`, `KeysConfig`, `CameraConfig`, `UiConfig`, `Theme` and
/// [`ActivePalette`] resources.
pub struct EditorPlugin;

impl Plugin for EditorPlugin {
    fn build(&self, app: &mut App) {
        let config = *app
            .world()
            .get_resource::<EditorConfig>()
            .expect("EditorPlugin needs the EditorConfig resource");
        app.insert_resource(EditorState::from(config))
            .init_resource::<PointerCaptured>()
            .init_resource::<Capturing>()
            .init_resource::<ViewDrag>()
            .init_resource::<KeyboardCaptured>()
            .add_systems(Startup, spawn_preview)
            .add_systems(
                Update,
                (
                    (select_tool, resize_brush, edit_with_mouse, draw_preview)
                        .chain()
                        .after(CaptureSet),
                    undo_keys,
                ),
            );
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
pub(crate) fn cursor_world(
    window: &Window,
    camera: &Camera,
    transform: &GlobalTransform,
) -> Option<Vec2> {
    let cursor = window.cursor_position()?;
    camera.viewport_to_world_2d(transform, cursor).ok()
}

fn pressed_button(mouse: &ButtonInput<MouseButton>) -> Option<Button> {
    if mouse.pressed(MouseButton::Left) {
        Some(Button::Primary)
    } else if mouse.pressed(MouseButton::Right) {
        Some(Button::Secondary)
    } else {
        None
    }
}

fn edit_with_mouse(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    mouse: Res<ButtonInput<MouseButton>>,
    pointer: PointerFree,
    state: Res<EditorState>,
    mut last: Local<Option<Vec2>>,
    mut commands: MessageWriter<SimCommand>,
) {
    // The pan key turns the left button into a view drag; one tool changes nothing.
    if pointer.dragging_view() || state.tool == EditTool::Follow {
        *last = None;
        return;
    }
    let Some(button) = pressed_button(&mouse) else {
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
    if last.is_none() {
        commands.write(SimCommand::BeginUndoStep);
    }
    for edit in edits_for(&state, button, point, *last) {
        commands.write(SimCommand::Edit(edit));
    }
    *last = Some(point);
}

/// Whether the preview warns: the button held erases, or the tool cannot be used here.
pub fn preview_warns(tool: EditTool, button: Option<Button>, blocked: bool) -> bool {
    match tool {
        EditTool::Walls => button == Some(Button::Secondary),
        EditTool::Food => blocked || button == Some(Button::Secondary),
        EditTool::Nest => blocked,
        EditTool::Pheromones => button.is_some(),
        EditTool::Follow => false,
    }
}

/// Disc under the cursor; an outline is drawn around it with gizmos.
#[derive(Component)]
struct BrushPreview;

/// In front of the scene.
const PREVIEW_LAYER: f32 = 10.0;

fn spawn_preview(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn((
        BrushPreview,
        Mesh2d(meshes.add(Circle::new(1.0))),
        MeshMaterial2d(materials.add(Color::NONE)),
        Visibility::Hidden,
    ));
}

/// Settings and state that decide how the preview looks.
#[derive(bevy::ecs::system::SystemParam)]
struct PreviewLook<'w> {
    state: Res<'w, EditorState>,
    config: Res<'w, EditorConfig>,
    palette: Res<'w, ActivePalette>,
    theme: Res<'w, Theme>,
    sim: Res<'w, Sim>,
    capturing: Res<'w, Capturing>,
}

impl PreviewLook<'_> {
    fn radius(&self) -> f32 {
        match self.state.tool {
            EditTool::Walls | EditTool::Pheromones => self.state.brush_radius,
            EditTool::Food => self.state.food_radius,
            EditTool::Nest => self.sim.world().nest.radius,
            EditTool::Follow => 0.0,
        }
    }

    fn color(&self, button: Option<Button>, point: Vec2) -> Color {
        let palette = &self.palette.palette;
        if preview_warns(self.state.tool, button, self.sim.world().is_blocked(point)) {
            return palette.error.unwrap_or(self.theme.error).into();
        }
        match self.state.tool {
            EditTool::Walls => return self.palette.walls(),
            EditTool::Food => palette.food,
            EditTool::Nest => palette.nest,
            EditTool::Pheromones | EditTool::Follow => palette.accent,
        }
        .into()
    }
}

fn draw_preview(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    mouse: Res<ButtonInput<MouseButton>>,
    pointer: PointerFree,
    look: PreviewLook,
    disc: Single<
        (
            &mut Transform,
            &mut Visibility,
            &MeshMaterial2d<ColorMaterial>,
        ),
        With<BrushPreview>,
    >,
    mut drawing: (ResMut<Assets<ColorMaterial>>, Gizmos),
) {
    let (mut place, mut visibility, material) = disc.into_inner();
    let (camera, transform) = *camera;
    let point = cursor_world(&window, camera, transform)
        .filter(|_| !pointer.captured.0 && !pointer.dragging_view())
        .filter(|_| look.state.tool != EditTool::Follow && !look.capturing.0);
    let Some(point) = point else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let radius = look.radius();
    let color = look.color(pressed_button(&mouse), point);
    visibility.set_if_neq(Visibility::Visible);
    *place = Transform::from_translation(point.extend(PREVIEW_LAYER))
        .with_scale(Vec3::new(radius, radius, 1.0));
    let (materials, gizmos) = &mut drawing;
    let fill = color.with_alpha(look.config.preview_opacity);
    // Only written when it changes: a write uploads the material again.
    if materials.get(material).is_some_and(|m| m.color != fill) {
        if let Some(mut material) = materials.get_mut(material) {
            material.color = fill;
        }
    }
    gizmos.circle_2d(Isometry2d::from_translation(point), radius, color);
}

/// Keys selecting a tool.
fn select_tool(
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeysConfig>,
    captured: Res<KeyboardCaptured>,
    mut state: ResMut<EditorState>,
) {
    if captured.0 {
        return;
    }
    for (key, tool) in [
        (bindings.tool_walls, EditTool::Walls),
        (bindings.tool_food, EditTool::Food),
        (bindings.tool_nest, EditTool::Nest),
        (bindings.tool_pheromones, EditTool::Pheromones),
        (bindings.tool_follow, EditTool::Follow),
    ] {
        if keys.just_pressed(key) {
            state.tool = tool;
        }
    }
}

/// Cmd or Ctrl with the undo character; Shift redoes. Holding the keys repeats.
fn undo_keys(
    mut typed: MessageReader<KeyboardInput>,
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeysConfig>,
    captured: Res<KeyboardCaptured>,
    mut commands: MessageWriter<SimCommand>,
) {
    let command = keys.any_pressed([
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
    ]);
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let undo = bindings.undo.to_lowercase().to_string();
    for input in typed.read() {
        let Key::Character(character) = &input.logical_key else {
            continue;
        };
        if !command || captured.0 || !input.state.is_pressed() || character.to_lowercase() != undo {
            continue;
        }
        commands.write(if shift {
            SimCommand::Redo
        } else {
            SimCommand::Undo
        });
    }
}

/// Settings of the brush resizing.
#[derive(bevy::ecs::system::SystemParam)]
struct ResizeSettings<'w> {
    bindings: Res<'w, KeysConfig>,
    config: Res<'w, EditorConfig>,
    camera: Res<'w, CameraConfig>,
    ui: Res<'w, UiConfig>,
}

/// The wheel resizes the brush, or the next food source, while its key is held.
fn resize_brush(
    mut wheel: MessageReader<MouseWheel>,
    keys: Res<ButtonInput<KeyCode>>,
    pointer: Res<PointerCaptured>,
    settings: ResizeSettings,
    mut state: ResMut<EditorState>,
) {
    // Systems such as macOS turn the wheel sideways while Shift is held.
    let lines: f32 = wheel
        .read()
        .map(|w| wheel_lines(w, settings.camera.pixels_per_line).element_sum())
        .sum();
    if lines == 0.0 || pointer.0 || !keys.pressed(settings.bindings.brush_size) {
        return;
    }
    let factor = (1.0 + settings.config.brush_step).powf(lines);
    let sliders = &settings.ui.sliders;
    let (radius, bounds) = match state.tool {
        EditTool::Walls | EditTool::Pheromones => (&mut state.brush_radius, sliders.brush_radius),
        EditTool::Food => (&mut state.food_radius, sliders.food_radius),
        EditTool::Nest | EditTool::Follow => return,
    };
    *radius = (*radius * factor).clamp(bounds.min, bounds.max);
}
