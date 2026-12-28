//! List of the mouse and keyboard controls, read from `[keys]` so it is always right.

use bevy_egui::egui;

use crate::config::KeysConfig;
use crate::input::key_name;

/// The keys that undo, or redo.
pub fn undo_keys(keys: &KeysConfig, redo: bool) -> String {
    let command = if cfg!(target_os = "macos") {
        "Cmd"
    } else {
        "Ctrl"
    };
    let key = keys.undo.to_uppercase();
    if redo {
        format!("{command} + Shift + {key}")
    } else {
        format!("{command} + {key}")
    }
}

/// Draws the page.
pub fn show(ui: &mut egui::Ui, keys: &KeysConfig) {
    egui::Grid::new("controls")
        .num_columns(2)
        .show(ui, |ui| sections(ui, keys));
}

fn sections(ui: &mut egui::Ui, keys: &KeysConfig) {
    let name = key_name;
    let tools = [
        keys.tool_walls,
        keys.tool_food,
        keys.tool_nest,
        keys.tool_pheromones,
        keys.tool_follow,
    ]
    .map(name)
    .join(" ");
    section(
        ui,
        "Mouse",
        [
            ("Left button".into(), "Use the selected tool"),
            ("Right button".into(), "Erase walls, remove food"),
            ("Wheel or pinch".into(), "Zoom"),
            (
                format!("Middle drag, or {} + left drag", name(keys.pan)),
                "Move the view",
            ),
            (
                format!("{} + wheel", name(keys.brush_size)),
                "Resize the brush",
            ),
        ],
    );
    section(
        ui,
        "Simulation",
        [
            (name(keys.pause), "Pause or resume"),
            (name(keys.step), "Advance one step while paused"),
            (name(keys.reset), "Restart with the same seed"),
        ],
    );
    section(
        ui,
        "Map",
        [
            (
                name(keys.ground_layer),
                "Show the trail, the traffic or nothing",
            ),
            (tools, "Walls, food, nest, pheromone eraser, follow an ant"),
            (undo_keys(keys, false), "Undo"),
            (undo_keys(keys, true), "Redo"),
        ],
    );
    section(
        ui,
        "Window",
        [
            (name(keys.fit_view), "Frame the whole map"),
            (name(keys.drawer), "Stats, parameters, map and look"),
            (name(keys.menu), "Menu, or back"),
            (name(keys.help), "This list"),
            (name(keys.fullscreen), "Full screen"),
            (name(keys.screenshot), "Picture of the scene"),
        ],
    );
}

/// Title and rows; every section shares the columns of the grid.
fn section<const N: usize>(ui: &mut egui::Ui, title: &str, rows: [(String, &str); N]) {
    ui.heading(title);
    ui.end_row();
    let accent = ui.visuals().hyperlink_color;
    for (control, action) in rows {
        ui.label(egui::RichText::new(control).color(accent));
        ui.label(action);
        ui.end_row();
    }
}
