//! Text fields.

use bevy_egui::egui;

/// A field for a name, as wide as its container. Returns whether Enter was pressed to save
/// under the typed name. With `ready`, one can type without having to click it first.
pub fn name_field(ui: &mut egui::Ui, name: &mut String, hint: &str, ready: bool) -> bool {
    let field = egui::TextEdit::singleline(name)
        .hint_text(hint)
        .desired_width(f32::INFINITY);
    let field = ui.add(field);
    // Enter leaves the field; read before taking the keyboard again.
    let entered = field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
    if ready && ui.memory(|memory| memory.focused().is_none()) {
        field.request_focus();
    }
    entered && !name.trim().is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether `typed`, then `key`, save the name.
    fn saves(typed: &str, key: egui::Key) -> bool {
        let ctx = egui::Context::default();
        let (mut name, mut saved) = (typed.to_owned(), false);
        let press = egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        for events in [vec![], vec![press]] {
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                saved = name_field(ui, &mut name, "name", true);
            });
            output.textures_delta.clear();
        }
        saved
    }

    #[test]
    fn enter_saves_a_name() {
        assert!(saves("My map", egui::Key::Enter));
        assert!(!saves("  ", egui::Key::Enter));
        assert!(!saves("My map", egui::Key::Escape));
    }
}
