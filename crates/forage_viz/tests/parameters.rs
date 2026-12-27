//! Settings of the Parameters page.

use std::collections::HashSet;

use forage_viz::config::AppConfig;
use forage_viz::ui::{changed_in, GROUPS, SETTINGS};

#[test]
fn settings_are_named_explained_and_grouped() {
    let names: HashSet<_> = SETTINGS.iter().map(|s| s.name).collect();
    assert_eq!(names.len(), SETTINGS.len());
    for setting in SETTINGS {
        assert!(!setting.hint.is_empty(), "{}", setting.name);
        let known = GROUPS.iter().any(|(group, _)| *group == setting.group);
        assert!(known, "{}", setting.group);
    }
    for (group, _) in GROUPS {
        assert!(SETTINGS.iter().any(|s| s.group == group), "{group}");
    }
}

#[test]
fn each_setting_changes_its_own_parameter() {
    let config = AppConfig::embedded().unwrap();
    let defaults = config.forage_params();
    for (i, setting) in SETTINGS.iter().enumerate() {
        let mut params = defaults.clone();
        let bounds = (setting.bounds)(&config.ui.sliders);
        let value = (setting.value)(&mut params);
        assert!(bounds.range().contains(value), "{}", setting.name);
        *value += 0.01;
        for (j, other) in SETTINGS.iter().enumerate() {
            let moved = *(other.value)(&mut params) != *(other.value)(&mut defaults.clone());
            assert_eq!(moved, i == j, "{} and {}", setting.name, other.name);
        }
    }
}

#[test]
fn groups_count_their_changes() {
    let defaults = AppConfig::embedded().unwrap().forage_params();
    let mut params = defaults.clone();
    for (group, _) in GROUPS {
        assert_eq!(changed_in(group, &params, &defaults), 0, "{group}");
    }
    params.ants.count += 1;
    params.ants.scout_rate += 1.0;
    params.climate.day_night = true;
    assert_eq!(changed_in("Colony", &params, &defaults), 2);
    assert_eq!(changed_in("Climate", &params, &defaults), 1);
    assert_eq!(changed_in("Trail", &params, &defaults), 0);
}
