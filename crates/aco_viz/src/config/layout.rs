//! `[instance]` and `[layouts]`: active city layout and layout presets.

use aco_core::{InstanceConfig, LayoutKind};
use bevy::prelude::Resource;
use serde::Deserialize;

/// `[instance]`: which layout generates the cities at startup.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstanceSection {
    /// Active layout; its values come from `[layouts]`.
    pub layout: LayoutKind,
}

/// `[layouts.uniform]`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UniformPreset {
    /// Number of cities.
    pub count: usize,
    /// Rectangle width, in world units.
    pub width: f64,
    /// Rectangle height, in world units.
    pub height: f64,
}

/// `[layouts.circle]`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CirclePreset {
    /// Number of cities.
    pub count: usize,
    /// Circle radius, in world units.
    pub radius: f64,
}

/// `[layouts.clusters]`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClustersPreset {
    /// Number of clusters.
    pub clusters: usize,
    /// Cities per cluster.
    pub per_cluster: usize,
    /// Maximum distance of a city from its cluster centre, in world units.
    pub spread: f64,
    /// Rectangle width, in world units.
    pub width: f64,
    /// Rectangle height, in world units.
    pub height: f64,
}

/// `[layouts]`: values used whenever a layout is selected.
///
/// As a resource it also remembers the values edited during the session, so
/// switching back to a layout restores its last settings.
#[derive(Debug, Clone, PartialEq, Deserialize, Resource)]
#[serde(deny_unknown_fields)]
pub struct LayoutPresets {
    /// Uniform random rectangle.
    pub uniform: UniformPreset,
    /// Evenly spaced on a circle.
    pub circle: CirclePreset,
    /// Clusters scattered in a rectangle.
    pub clusters: ClustersPreset,
}

impl LayoutPresets {
    /// Full generator configuration of the `kind` layout.
    pub fn get(&self, kind: LayoutKind) -> InstanceConfig {
        match kind {
            LayoutKind::Uniform => {
                let UniformPreset {
                    count,
                    width,
                    height,
                } = self.uniform;
                InstanceConfig::Uniform {
                    count,
                    width,
                    height,
                }
            }
            LayoutKind::Circle => {
                let CirclePreset { count, radius } = self.circle;
                InstanceConfig::Circle { count, radius }
            }
            LayoutKind::Clusters => {
                let ClustersPreset {
                    clusters,
                    per_cluster,
                    spread,
                    width,
                    height,
                } = self.clusters;
                InstanceConfig::Clusters {
                    clusters,
                    per_cluster,
                    spread,
                    width,
                    height,
                }
            }
        }
    }

    /// Remembers `layout`'s values as the preset of its kind.
    pub fn remember(&mut self, layout: &InstanceConfig) {
        match *layout {
            InstanceConfig::Uniform {
                count,
                width,
                height,
            } => {
                self.uniform = UniformPreset {
                    count,
                    width,
                    height,
                }
            }
            InstanceConfig::Circle { count, radius } => {
                self.circle = CirclePreset { count, radius }
            }
            InstanceConfig::Clusters {
                clusters,
                per_cluster,
                spread,
                width,
                height,
            } => {
                self.clusters = ClustersPreset {
                    clusters,
                    per_cluster,
                    spread,
                    width,
                    height,
                }
            }
        }
    }
}
