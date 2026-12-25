//! Configuration loading and validation.

use forage_viz::config::{AppConfig, ConfigError, ConfigOrigin, DEFAULT_CONFIG};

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
    let text = with("background = \"#0E1117\"", "background = \"not-a-color\"");
    assert!(matches!(parse(&text), Err(ConfigError::Parse { .. })));
}

#[test]
fn non_positive_size_is_rejected() {
    let text = with("panel_width = 320.0", "panel_width = 0.0");
    let error = parse(&text).unwrap_err();
    assert!(error.to_string().contains("ui.panel_width"), "{error}");
}

#[test]
fn missing_file_reports_its_path() {
    let path = std::path::Path::new("does/not/exist.toml");
    let error = AppConfig::from_file(path).unwrap_err();
    assert!(matches!(error, ConfigError::Io { .. }));
    assert!(error.to_string().contains("does/not/exist.toml"));
}
