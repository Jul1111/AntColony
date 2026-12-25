//! Error types.

use thiserror::Error;

/// Errors raised when building or configuring a simulation.
#[derive(Debug, Error, Clone, PartialEq)]
pub enum ForageError {
    /// A parameter is outside its valid domain.
    #[error("invalid parameter `{name}`: {reason}")]
    InvalidParameter {
        /// Name of the offending parameter.
        name: &'static str,
        /// Human readable explanation.
        reason: String,
    },

    /// A map cannot be built (e.g. the nest is inside a wall).
    #[error("invalid map: {0}")]
    InvalidMap(String),

    /// An edit cannot be applied (e.g. food placed inside a wall).
    #[error("invalid edit: {0}")]
    InvalidEdit(String),
}

/// Convenience result alias.
pub type ForageResult<T> = Result<T, ForageError>;

impl ForageError {
    pub(crate) fn param(name: &'static str, reason: impl Into<String>) -> Self {
        Self::InvalidParameter {
            name,
            reason: reason.into(),
        }
    }
}

/// Checks that `value` is finite and `> 0`.
pub(crate) fn positive(name: &'static str, value: f32) -> ForageResult<()> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(ForageError::param(name, "must be a finite number > 0"))
    }
}

/// Checks that `value` is finite and `>= 0`.
pub(crate) fn non_negative(name: &'static str, value: f32) -> ForageResult<()> {
    if value.is_finite() && value >= 0.0 {
        Ok(())
    } else {
        Err(ForageError::param(name, "must be a finite number >= 0"))
    }
}
