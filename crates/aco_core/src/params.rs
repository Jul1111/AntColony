//! Colony parameters, loaded from configuration.

use serde::{Deserialize, Serialize};

use crate::error::{AcoError, AcoResult};
use crate::variant::VariantConfig;

/// Parameters shared by every ACO variant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ColonyParams {
    /// Number of ants per iteration.
    pub ant_count: usize,
    /// Weight of the pheromone trail (α).
    pub alpha: f64,
    /// Weight of the heuristic visibility `1 / distance` (β).
    pub beta: f64,
    /// Global evaporation rate (ρ), in `(0, 1]`.
    pub evaporation: f64,
    /// Deposit factor (Q): a tour of length `L` deposits `Q / L`.
    pub deposit: f64,
    /// Pheromone level on every edge at reset (τ₀).
    pub initial_pheromone: f64,
    /// Random seed. `None` draws one at construction; reset reuses it.
    #[serde(default)]
    pub seed: Option<u64>,
    /// Variant-specific settings.
    pub variant: VariantConfig,
}

impl ColonyParams {
    /// Checks every parameter, including the variant's own.
    pub fn validate(&self) -> AcoResult<()> {
        if self.ant_count == 0 {
            return Err(AcoError::param("ant_count", "must be at least 1"));
        }
        non_negative("alpha", self.alpha)?;
        non_negative("beta", self.beta)?;
        if !(self.evaporation > 0.0 && self.evaporation <= 1.0) {
            return Err(AcoError::param("evaporation", "must be in (0, 1]"));
        }
        positive("deposit", self.deposit)?;
        positive("initial_pheromone", self.initial_pheromone)?;
        self.variant.validate()
    }
}

pub(crate) fn non_negative(name: &'static str, value: f64) -> AcoResult<()> {
    if value.is_finite() && value >= 0.0 {
        Ok(())
    } else {
        Err(AcoError::param(name, "must be a finite number >= 0"))
    }
}

pub(crate) fn positive(name: &'static str, value: f64) -> AcoResult<()> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(AcoError::param(name, "must be a finite number > 0"))
    }
}

pub(crate) fn unit_interval(name: &'static str, value: f64) -> AcoResult<()> {
    if (0.0..=1.0).contains(&value) {
        Ok(())
    } else {
        Err(AcoError::param(name, "must be in [0, 1]"))
    }
}
