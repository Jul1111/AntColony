//! HUD helpers that need no window: toasts and keyboard shortcuts.

use bevy::prelude::*;
use forage_viz::config::AppConfig;
use forage_viz::input::InputPlugin;
use forage_viz::notify::Notification;
use forage_viz::simulation::SimCommand;
use forage_viz::ui::Toasts;

fn texts(toasts: &Toasts) -> Vec<&str> {
    toasts
        .iter()
        .map(|t| t.notification.text.as_str())
        .collect()
}

#[test]
fn toasts_expire_in_order() {
    let mut toasts = Toasts::default();
    toasts.push(Notification::info("first"), 2.0);
    toasts.advance(1.0);
    toasts.push(Notification::error("second"), 2.0);
    assert_eq!(texts(&toasts), ["first", "second"]);
    toasts.advance(1.5);
    assert_eq!(texts(&toasts), ["second"]);
    toasts.advance(1.0);
    assert!(texts(&toasts).is_empty());
}

#[test]
fn repeated_notification_is_shown_once_and_kept_longer() {
    let mut toasts = Toasts::default();
    toasts.push(Notification::error("same"), 2.0);
    toasts.advance(1.5);
    toasts.push(Notification::error("same"), 2.0);
    assert_eq!(texts(&toasts), ["same"]);
    toasts.advance(1.5);
    assert_eq!(texts(&toasts), ["same"]);
}

#[test]
fn step_and_reset_keys_send_their_command() {
    let keys = AppConfig::embedded().unwrap().keys;
    for (key, expected) in [
        (keys.step, SimCommand::Step),
        (keys.reset, SimCommand::Reset),
    ] {
        let mut app = App::new();
        app.insert_resource(keys)
            .init_resource::<ButtonInput<KeyCode>>()
            .add_message::<SimCommand>()
            .add_plugins(InputPlugin);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        app.update();
        let mut sent = app.world_mut().resource_mut::<Messages<SimCommand>>();
        assert_eq!(sent.drain().collect::<Vec<_>>(), [expected]);
    }
}

#[test]
fn key_names_are_short() {
    let names = [
        (KeyCode::KeyR, "R"),
        (KeyCode::Digit1, "1"),
        (KeyCode::ArrowRight, "Right arrow"),
        (KeyCode::ShiftLeft, "Shift"),
        (KeyCode::Escape, "Esc"),
        (KeyCode::F1, "F1"),
        (KeyCode::Space, "Space"),
    ];
    for (key, name) in names {
        assert_eq!(forage_viz::input::key_name(key), name);
    }
}
