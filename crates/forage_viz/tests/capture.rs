//! Pictures of the scene.

use std::path::Path;

use bevy::asset::RenderAssetUsages;
use bevy::input::ButtonInput;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::render::view::screenshot::Screenshot;
use forage_viz::capture::{save, CapturePlugin, CaptureRequest, Capturing};
use forage_viz::config::AppConfig;
use forage_viz::input::KeyboardCaptured;

fn app() -> App {
    let config = AppConfig::embedded().unwrap();
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(config.keys)
        .insert_resource(config.capture)
        .add_plugins(CapturePlugin);
    app
}

fn capturing(app: &App) -> bool {
    app.world().resource::<Capturing>().0
}

fn pictures(app: &mut App) -> usize {
    app.world_mut()
        .query::<&Screenshot>()
        .iter(app.world())
        .count()
}

#[test]
fn the_interface_is_hidden_for_one_frame() {
    let mut app = app();
    app.update();
    assert!(!capturing(&app));
    app.world_mut().write_message(CaptureRequest);
    app.update();
    assert!(capturing(&app));
    assert_eq!(pictures(&mut app), 1);
    app.update();
    assert!(!capturing(&app));
}

#[test]
fn the_key_is_ignored_while_typing() {
    let mut app = app();
    let key = AppConfig::embedded().unwrap().keys.screenshot;
    app.insert_resource(KeyboardCaptured(true));
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    assert_eq!(pictures(&mut app), 0);
    app.insert_resource(KeyboardCaptured(false));
    app.update();
    assert_eq!(pictures(&mut app), 1);
}

#[test]
fn pictures_are_png_files_that_replace_nothing() {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("pictures");
    let _ = std::fs::remove_dir_all(&directory);
    let size = Extent3d {
        width: 4,
        height: 2,
        depth_or_array_layers: 1,
    };
    let image = Image::new_fill(
        size,
        TextureDimension::D2,
        &[200, 100, 50, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    let first = save(&image, &directory).unwrap();
    let second = save(&image, &directory).unwrap();
    assert_ne!(first, second);
    assert!(std::fs::read(first).unwrap().starts_with(b"\x89PNG"));
}
