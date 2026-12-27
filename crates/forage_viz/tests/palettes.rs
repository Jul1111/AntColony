//! User palettes: file format, saving, deleting, and the plugin run headless.

use std::path::PathBuf;

use bevy::prelude::*;
use forage_viz::config::{AppConfig, Palette, DEFAULT_CONFIG};
use forage_viz::notify::{Level, Notification};
use forage_viz::palettes::{self, PaletteError};
use forage_viz::palettes_plugin::{PaletteLibrary, PaletteRequest, PalettesPlugin};
use forage_viz::scene::ActivePalette;

/// Path of a palettes file that does not exist yet, in a fresh directory.
fn temp_file(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("palettes_{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    dir.join("palettes.toml")
}

fn built_in() -> Vec<Palette> {
    AppConfig::embedded().unwrap().theme.palettes
}

fn named(name: &str) -> Palette {
    Palette {
        name: name.into(),
        ..built_in()[1].clone()
    }
}

#[test]
fn saved_palettes_are_read_back() {
    let path = temp_file("round_trip");
    assert!(palettes::load(&path).unwrap().is_empty(), "missing file");
    palettes::save(&path, named("Mine"), &built_in()).unwrap();
    palettes::save(&path, named("Other · 2"), &built_in()).unwrap();
    assert_eq!(
        palettes::load(&path).unwrap(),
        [named("Mine"), named("Other · 2")]
    );
}

#[test]
fn exported_block_can_be_pasted_in_the_configuration() {
    let text = palettes::to_toml(&[named("Mine")]).unwrap();
    let config = format!("{DEFAULT_CONFIG}\n{text}");
    // Tables of one array may be defined anywhere in the file.
    let config = AppConfig::parse(&config, forage_viz::config::ConfigOrigin::Embedded).unwrap();
    assert_eq!(config.theme.find_palette("Mine"), Some(&named("Mine")));
}

#[test]
fn saving_again_replaces_the_palette() {
    let path = temp_file("replace");
    palettes::save(&path, named("Mine"), &built_in()).unwrap();
    let changed = Palette {
        food: built_in()[2].food,
        ..named("Mine")
    };
    let saved = palettes::save(&path, changed.clone(), &built_in()).unwrap();
    assert_eq!(saved, [changed]);
}

#[test]
fn built_in_and_empty_names_are_refused() {
    let path = temp_file("names");
    let taken = named(&built_in()[0].name);
    assert!(matches!(
        palettes::save(&path, taken, &built_in()),
        Err(PaletteError::BuiltIn(_))
    ));
    assert!(matches!(
        palettes::save(&path, named(" "), &built_in()),
        Err(PaletteError::EmptyName)
    ));
    assert!(!path.exists());
}

#[test]
fn broken_file_is_never_overwritten() {
    let path = temp_file("broken");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "oops").unwrap();
    assert!(matches!(
        palettes::save(&path, named("Mine"), &built_in()),
        Err(PaletteError::Parse { .. })
    ));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "oops");
}

fn request(app: &mut App, request: PaletteRequest) -> Notification {
    app.world_mut().write_message(request);
    app.update();
    let mut messages = app.world_mut().resource_mut::<Messages<Notification>>();
    messages.drain().last().expect("a notification was sent")
}

#[test]
fn plugin_saves_selects_and_deletes() {
    let mut config = AppConfig::embedded().unwrap();
    config.theme.user_palettes = temp_file("plugin");
    let active = ActivePalette::from_config(&config.theme, &config.render);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(config.theme)
        .insert_resource(active)
        .add_plugins(PalettesPlugin);
    app.update();

    let saved = request(&mut app, PaletteRequest::Save(Box::new(named("Mine"))));
    assert_eq!(saved.level, Level::Info, "{saved:?}");
    assert!(app.world().resource::<PaletteLibrary>().is_user("Mine"));
    let active = app.world().resource::<ActivePalette>();
    assert_eq!(active.palette, named("Mine"));

    let refused = request(
        &mut app,
        PaletteRequest::Save(Box::new(built_in()[0].clone())),
    );
    assert_eq!(refused.level, Level::Error);

    request(&mut app, PaletteRequest::Delete("Mine".into()));
    let library = app.world().resource::<PaletteLibrary>();
    assert!(library.user.is_empty());
    assert_eq!(library.built_in, built_in());
}

#[test]
fn a_ground_is_saved_with_its_colors_and_old_palettes_still_load() {
    use forage_viz::config::Ground;
    let card = built_in()
        .into_iter()
        .find(|p| p.ground == Ground::Card)
        .unwrap();
    let path = temp_file("ground");
    let mine = Palette {
        name: "Mine".into(),
        ..card
    };
    palettes::save(&path, mine.clone(), &built_in()).unwrap();
    assert_eq!(palettes::load(&path).unwrap(), [mine]);
    // A palette of the first kind is written without the new keys.
    let glow = built_in().into_iter().find(|p| p.ground.is_glow()).unwrap();
    let text = palettes::to_toml(std::slice::from_ref(&glow)).unwrap();
    assert!(
        !text.contains("ground") && !text.contains("floor"),
        "{text}"
    );
    std::fs::write(&path, text).unwrap();
    assert_eq!(palettes::load(&path).unwrap(), [glow]);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn day_and_night_switch_to_each_other() {
    let library = PaletteLibrary {
        built_in: built_in(),
        user: Vec::new(),
    };
    let night = library.find("Card · Night").unwrap();
    let day = library.pair(night).unwrap();
    assert_eq!(day.name, "Card · Day");
    assert_eq!(library.pair(day), Some(night));
    let glow = library.iter().find(|p| p.ground.is_glow()).unwrap();
    assert_eq!(library.pair(glow), None);
}
