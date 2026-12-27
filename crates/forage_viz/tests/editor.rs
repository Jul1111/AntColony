//! Mouse editor: which edits a click or a drag produces.

use forage_core::{Edit, Vec2};
use forage_viz::config::EditTool;
use forage_viz::editor::{edits_for, stroke, Button, EditorState};

fn state(tool: EditTool) -> EditorState {
    EditorState {
        tool,
        brush_radius: 10.0,
        food_radius: 20.0,
        food_amount: 500,
        food_sugar: 1.0,
    }
}

#[test]
fn stroke_stamps_every_half_radius() {
    let points = stroke(Vec2::ZERO, Vec2::new(20.0, 0.0), 10.0);
    assert_eq!(points.len(), 4);
    assert_eq!(points.last(), Some(&Vec2::new(20.0, 0.0)));
    assert!(points.windows(2).all(|w| w[0].distance(w[1]) <= 5.0 + 1e-4));
    assert_eq!(stroke(Vec2::ONE, Vec2::ONE, 10.0), vec![Vec2::ONE]);
}

#[test]
fn walls_paint_with_left_and_erase_with_right() {
    let p = Vec2::new(5.0, 5.0);
    assert_eq!(
        edits_for(&state(EditTool::Walls), Button::Primary, p, None),
        vec![Edit::PaintWalls {
            center: p,
            radius: 10.0
        }]
    );
    assert_eq!(
        edits_for(&state(EditTool::Walls), Button::Secondary, p, None),
        vec![Edit::EraseWalls {
            center: p,
            radius: 10.0
        }]
    );
}

#[test]
fn dragging_a_brush_fills_the_gap() {
    let edits = edits_for(
        &state(EditTool::Pheromones),
        Button::Primary,
        Vec2::new(40.0, 0.0),
        Some(Vec2::ZERO),
    );
    assert_eq!(edits.len(), 8);
    assert!(edits
        .iter()
        .all(|e| matches!(e, Edit::ErasePheromones { radius, .. } if *radius == 10.0)));
}

#[test]
fn food_and_nest_act_once_per_press() {
    let p = Vec2::new(30.0, 30.0);
    assert_eq!(
        edits_for(&state(EditTool::Food), Button::Primary, p, None),
        vec![Edit::AddFood {
            position: p,
            radius: 20.0,
            amount: 500,
            sugar: 1.0,
            places: None,
        }]
    );
    assert!(edits_for(&state(EditTool::Food), Button::Primary, p, Some(Vec2::ZERO)).is_empty());
    assert_eq!(
        edits_for(&state(EditTool::Food), Button::Secondary, p, None),
        vec![Edit::RemoveFood { position: p }]
    );
    assert_eq!(
        edits_for(&state(EditTool::Nest), Button::Primary, p, None),
        vec![Edit::MoveNest { position: p }]
    );
    assert!(edits_for(&state(EditTool::Nest), Button::Secondary, p, None).is_empty());
}

#[test]
fn preview_warns_when_erasing_or_misplaced() {
    use Button::{Primary, Secondary};
    let warns = forage_viz::editor::preview_warns;
    assert!(!warns(EditTool::Walls, Some(Primary), true));
    assert!(warns(EditTool::Walls, Some(Secondary), false));
    assert!(warns(EditTool::Food, None, true));
    assert!(!warns(EditTool::Food, Some(Primary), false));
    assert!(warns(EditTool::Nest, None, true));
    assert!(!warns(EditTool::Pheromones, None, false));
    assert!(warns(EditTool::Pheromones, Some(Primary), false));
}
