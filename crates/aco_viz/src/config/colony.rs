//! `[colony]` and `[variants]`: colony parameters and variant presets.

use aco_core::{ColonyParams, DepositSource, VariantConfig, VariantKind};
use bevy::prelude::Resource;
use serde::Deserialize;

/// `[colony]`: parameters shared by every variant, plus the active variant.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ColonySection {
    /// Number of ants.
    pub ant_count: usize,
    /// Pheromone weight (α).
    pub alpha: f64,
    /// Visibility weight (β).
    pub beta: f64,
    /// Global evaporation rate (ρ).
    pub evaporation: f64,
    /// Deposit factor (Q).
    pub deposit: f64,
    /// Initial pheromone (τ₀).
    pub initial_pheromone: f64,
    /// Random seed; `None` draws one at startup.
    #[serde(default)]
    pub seed: Option<u64>,
    /// Variant active at startup; its values come from `[variants]`.
    pub variant: VariantKind,
}

impl ColonySection {
    /// Combines this section with the variant presets into core parameters.
    pub fn to_params(&self, presets: &VariantPresets) -> ColonyParams {
        ColonyParams {
            ant_count: self.ant_count,
            alpha: self.alpha,
            beta: self.beta,
            evaporation: self.evaporation,
            deposit: self.deposit,
            initial_pheromone: self.initial_pheromone,
            seed: self.seed,
            variant: presets.get(self.variant),
        }
    }
}

/// `[variants.acs]`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AcsPreset {
    /// Exploitation probability (q₀).
    pub q0: f64,
    /// Local evaporation rate (ξ).
    pub local_evaporation: f64,
}

/// `[variants.max_min]`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaxMinPreset {
    /// Lower pheromone bound.
    pub tau_min: f64,
    /// Upper pheromone bound.
    pub tau_max: f64,
    /// Which tour deposits.
    pub deposit_source: DepositSource,
}

/// `[variants]`: values used whenever a variant is selected.
///
/// As a resource it also remembers the values edited during the session, so
/// switching back to a variant restores its last settings.
#[derive(Debug, Clone, PartialEq, Deserialize, Resource)]
#[serde(deny_unknown_fields)]
pub struct VariantPresets {
    /// Ant Colony System.
    pub acs: AcsPreset,
    /// MAX-MIN Ant System.
    pub max_min: MaxMinPreset,
}

impl VariantPresets {
    /// Full configuration of the `kind` variant.
    pub fn get(&self, kind: VariantKind) -> VariantConfig {
        match kind {
            VariantKind::Acs => VariantConfig::Acs {
                q0: self.acs.q0,
                local_evaporation: self.acs.local_evaporation,
            },
            VariantKind::MaxMin => VariantConfig::MaxMin {
                tau_min: self.max_min.tau_min,
                tau_max: self.max_min.tau_max,
                deposit_source: self.max_min.deposit_source,
            },
        }
    }

    /// Remembers `variant`'s values as the preset of its kind.
    pub fn remember(&mut self, variant: &VariantConfig) {
        match *variant {
            VariantConfig::Acs {
                q0,
                local_evaporation,
            } => {
                self.acs = AcsPreset {
                    q0,
                    local_evaporation,
                }
            }
            VariantConfig::MaxMin {
                tau_min,
                tau_max,
                deposit_source,
            } => {
                self.max_min = MaxMinPreset {
                    tau_min,
                    tau_max,
                    deposit_source,
                }
            }
        }
    }
}
