//! Configuration loading and validation.

use std::path::PathBuf;

use forage_viz::config::{config_path, AppConfig, ConfigError, ConfigOrigin, DEFAULT_CONFIG};

fn with(original: &str, replacement: &str) -> String {
    assert!(
        DEFAULT_CONFIG.contains(original),
        "test setup: `{original}` not found in default config"
    );
    DEFAULT_CONFIG.replacen(original, replacement, 1)
}

fn parse(text: &str) -> Result<AppConfig, ConfigError> {
    AppConfig::parse(text, ConfigOrigin::Embedded)
}

#[test]
fn default_config_is_valid() {
    let config = AppConfig::embedded().expect("default config must load");
    assert_eq!(config.window.title, "AntColony");
}

#[test]
fn unknown_key_is_rejected() {
    let text = with("[ui]\n", "[ui]\ntypo = 1\n");
    assert!(matches!(parse(&text), Err(ConfigError::Parse { .. })));
}

#[test]
fn invalid_color_is_rejected() {
    let text = with("panel = \"#1C1E23\"", "panel = \"not-a-color\"");
    assert!(matches!(parse(&text), Err(ConfigError::Parse { .. })));
}

#[test]
fn non_positive_size_is_rejected() {
    let text = with("drawer_width = 340.0", "drawer_width = 0.0");
    let error = parse(&text).unwrap_err();
    assert!(error.to_string().contains("ui.drawer_width"), "{error}");
}

#[test]
fn missing_file_reports_its_path() {
    let path = std::path::Path::new("does/not/exist.toml");
    let error = AppConfig::from_file(path).unwrap_err();
    assert!(matches!(error, ConfigError::Io { .. }));
    assert!(error.to_string().contains("does/not/exist.toml"));
}

#[test]
fn simulation_parameters_are_validated() {
    let text = with("speed = 25.0", "speed = -1.0");
    let error = parse(&text).unwrap_err();
    assert!(error.to_string().contains("ants.speed"), "{error}");
}

#[test]
fn seed_is_optional() {
    let config = AppConfig::embedded().unwrap();
    assert_eq!(config.simulation.seed, None);
    let text = with("# seed = 42", "seed = 42");
    assert_eq!(parse(&text).unwrap().simulation.seed, Some(42));
}

#[test]
fn theme_values_are_bounded() {
    let text = with("glow = 0.6 ", "glow = 1.5 ");
    let error = parse(&text).unwrap_err();
    assert!(error.to_string().contains("theme.glow"), "{error}");
}

#[test]
fn slider_bounds_must_be_ordered() {
    let text = with("threshold = [0.01, 10.0]", "threshold = [10.0, 0.01]");
    let error = parse(&text).unwrap_err();
    assert!(
        error.to_string().contains("ui.sliders.threshold"),
        "{error}"
    );
}

#[test]
fn initial_speed_must_fit_the_slider() {
    let text = with("speed = 10.0 ", "speed = 500.0 ");
    let error = parse(&text).unwrap_err();
    assert!(error.to_string().contains("simulation.speed"), "{error}");
}

#[test]
fn keys_are_bevy_key_codes() {
    let config = AppConfig::embedded().unwrap();
    assert_eq!(config.keys.pause, bevy::prelude::KeyCode::Space);
    let text = with("pause = \"Space\"", "pause = \"NotAKey\"");
    assert!(matches!(parse(&text), Err(ConfigError::Parse { .. })));
}

#[test]
fn editor_values_must_fit_their_sliders() {
    let text = with("brush_radius = 12.0", "brush_radius = 500.0");
    let error = parse(&text).unwrap_err();
    assert!(error.to_string().contains("editor"), "{error}");
}

#[test]
fn unknown_editor_tool_is_rejected() {
    let text = with("tool = \"follow\"", "tool = \"lasers\"");
    assert!(matches!(parse(&text), Err(ConfigError::Parse { .. })));
}

#[test]
fn startup_palette_must_exist() {
    let text = with("palette = \"Card · Night\"", "palette = \"Nope\"");
    let error = parse(&text).unwrap_err();
    assert!(error.to_string().contains("theme.palette"), "{error}");
}

#[test]
fn twelve_palettes_ship_by_default() {
    assert_eq!(AppConfig::embedded().unwrap().theme.palettes.len(), 12);
}

#[test]
fn ant_sprite_size_must_be_a_power_of_two() {
    let text = with("ant_sprite_pixels = 64", "ant_sprite_pixels = 48");
    let error = parse(&text).unwrap_err();
    assert!(error.to_string().contains("ant_sprite_pixels"), "{error}");
}

#[test]
fn max_zoom_cannot_be_below_min_zoom() {
    let text = with("max_zoom = 8.0", "max_zoom = 0.5");
    let error = parse(&text).unwrap_err();
    assert!(error.to_string().contains("camera.max_zoom"), "{error}");
}

#[test]
fn vignette_intensity_is_bounded() {
    let text = with("vignette_intensity = 0.45", "vignette_intensity = 2.0");
    let error = parse(&text).unwrap_err();
    assert!(
        error.to_string().contains("render.vignette_intensity"),
        "{error}"
    );
}

#[test]
fn speed_presets_stay_within_the_slider() {
    let text = with("speed_presets = [1.0,", "speed_presets = [0.1,");
    let error = parse(&text).unwrap_err();
    assert!(error.to_string().contains("ui.speed_presets"), "{error}");
}

#[test]
fn partial_file_is_completed_with_the_defaults() {
    let config = parse("[ants]\nspeed = 42.0\n[ui.style]\ntext_size = 18.0\n").unwrap();
    let default = AppConfig::embedded().unwrap();
    assert_eq!(config.ants.speed, 42.0);
    assert_eq!(config.ants.count, default.ants.count);
    assert_eq!(config.ui.style.text_size, 18.0);
    assert_eq!(config.keys, default.keys);
    assert_eq!(parse("").unwrap(), default);
}

#[test]
fn typo_in_a_partial_file_is_rejected() {
    let error = parse("[ants]\nspede = 42.0\n").unwrap_err();
    assert!(error.to_string().contains("spede"), "{error}");
}

#[test]
fn palettes_are_added_or_replaced_by_name() {
    let default = AppConfig::embedded().unwrap().theme;
    let block = |name: &str| {
        let colors: String = ["home", "food", "walls", "nest", "ants", "accent", "tint"]
            .map(|c| format!("{c} = \"#010203\"\n"))
            .concat();
        format!("[[theme.palettes]]\nname = \"{name}\"\n{colors}")
    };
    let first = &default.palettes[0].name;
    let theme = parse(&format!("{}{}", block("Mine"), block(first)))
        .unwrap()
        .theme;
    assert_eq!(theme.palettes.len(), default.palettes.len() + 1);
    assert_ne!(theme.palettes[0], default.palettes[0]);
    assert!(theme.find_palette("Mine").is_some());
}

#[test]
fn old_evaporation_key_points_to_the_lifetime() {
    let error = parse("[pheromones]\nevaporation = 0.05\n").unwrap_err();
    let text = error.to_string();
    assert!(
        text.contains("evaporation") && text.contains("lifetime"),
        "{text}"
    );
}

#[test]
fn keys_of_the_old_model_are_rejected_by_name() {
    for key in ["decay_time", "bounce_spread_deg"] {
        let section = if key == "decay_time" {
            "pheromones"
        } else {
            "ants"
        };
        let error = parse(&format!("[{section}]\n{key} = 1.0\n")).unwrap_err();
        assert!(error.to_string().contains(key), "{error}");
    }
}

#[test]
fn palettes_saved_with_a_home_color_still_load() {
    let palette = "[[theme.palettes]]\nname = \"Old\"\nhome = \"#010203\"\nfood = \"#010203\"\n\
        walls = \"#010203\"\nnest = \"#010203\"\nants = \"#010203\"\naccent = \"#010203\"\n\
        tint = \"#010203\"\n";
    assert!(parse(palette).unwrap().theme.find_palette("Old").is_some());
    let without_walls = palette.replace("walls = \"#010203\"\n", "");
    assert!(parse(&without_walls).is_err(), "missing colors are errors");
}

#[test]
fn the_pair_of_a_palette_must_exist() {
    let text = with("pair = \"Card · Day\"", "pair = \"Nope\"");
    let error = parse(&text).unwrap_err();
    assert!(error.to_string().contains("Nope"), "{error}");
}

#[test]
fn command_line_gives_the_configuration_or_an_error() {
    let path = |args: &[&str]| config_path(args.iter().map(Into::into));
    assert_eq!(path(&[]), Ok(None));
    let mine = Ok(Some(PathBuf::from("my.toml")));
    assert_eq!(path(&["--config", "my.toml"]), mine);
    assert_eq!(path(&["--config=my.toml"]), mine);
    assert_eq!(path(&["-psn_0_12345", "--config", "my.toml"]), mine);
    for wrong in [
        &["--config"][..],
        &["--config="],
        &["--confg", "my.toml"],
        &["my.toml"],
    ] {
        let error = path(wrong).expect_err("must be refused");
        assert!(error.contains("usage:"), "{error}");
    }
}
