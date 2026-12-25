//! Configuration loading and validation.

use aco_viz::config::{AppConfig, ConfigError, ConfigOrigin, DEFAULT_CONFIG};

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
    let text = with("[render]\n", "[render]\ntypo = 1\n");
    assert!(matches!(parse(&text), Err(ConfigError::Parse { .. })));
}

#[test]
fn invalid_color_is_rejected() {
    let text = with("background = \"#0E1117\"", "background = \"not-a-color\"");
    assert!(matches!(parse(&text), Err(ConfigError::Parse { .. })));
}

#[test]
fn invalid_key_name_is_rejected() {
    let text = with("toggle_pause = \"Space\"", "toggle_pause = \"Spacebar\"");
    assert!(matches!(parse(&text), Err(ConfigError::Parse { .. })));
}

#[test]
fn out_of_domain_colony_value_is_rejected() {
    let text = with("evaporation = 0.1 ", "evaporation = 1.5 ");
    assert!(matches!(parse(&text), Err(ConfigError::Invalid { .. })));
}

#[test]
fn reversed_slider_range_is_rejected() {
    let text = with("alpha = [0.0, 5.0]", "alpha = [5.0, 0.0]");
    let error = parse(&text).unwrap_err();
    assert!(error.to_string().contains("ui.ranges.alpha"), "{error}");
}

#[test]
fn missing_file_reports_its_path() {
    let path = std::path::Path::new("does/not/exist.toml");
    let error = AppConfig::from_file(path).unwrap_err();
    assert!(matches!(error, ConfigError::Io { .. }));
    assert!(error.to_string().contains("does/not/exist.toml"));
}

#[test]
fn active_variant_comes_from_its_preset() {
    let text = with("variant = \"acs\"", "variant = \"max_min\"");
    let config = parse(&text).unwrap();
    assert_eq!(
        config.colony_params().variant.kind(),
        aco_core::VariantKind::MaxMin
    );
}

#[test]
fn invalid_inactive_preset_is_rejected() {
    // MAX-MIN is not active, but its preset must still be valid.
    let text = with("tau_min = 0.001", "tau_min = 5.0");
    assert!(matches!(parse(&text), Err(ConfigError::Invalid { .. })));
}

#[test]
fn presets_remember_edited_values() {
    use aco_core::{VariantConfig, VariantKind};
    let mut presets = AppConfig::embedded().unwrap().variants;
    presets.remember(&VariantConfig::Acs {
        q0: 0.42,
        local_evaporation: 0.2,
    });
    assert_eq!(
        presets.get(VariantKind::Acs),
        VariantConfig::Acs {
            q0: 0.42,
            local_evaporation: 0.2
        }
    );
}

#[test]
fn active_layout_comes_from_its_preset() {
    let text = with("layout = \"uniform\"", "layout = \"clusters\"");
    let config = parse(&text).unwrap();
    assert_eq!(
        config.instance_config().kind(),
        aco_core::LayoutKind::Clusters
    );
    assert_eq!(config.instance_config().node_count(), 5 * 8);
}

#[test]
fn invalid_inactive_layout_is_rejected() {
    // Circle is not active, but its preset must still be valid.
    let text = with("radius = 500.0", "radius = -1.0");
    let error = parse(&text).unwrap_err();
    assert!(error.to_string().contains("layouts.circle"), "{error}");
}

#[test]
fn layout_presets_remember_edited_values() {
    use aco_core::{InstanceConfig, LayoutKind};
    let mut presets = AppConfig::embedded().unwrap().layouts;
    presets.remember(&InstanceConfig::Circle {
        count: 99,
        radius: 3.0,
    });
    assert_eq!(
        presets.get(LayoutKind::Circle),
        InstanceConfig::Circle {
            count: 99,
            radius: 3.0
        }
    );
}
