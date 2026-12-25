//! Error types for the ACO core.

use thiserror::Error;

/// Errors raised when building or configuring a colony.
#[derive(Debug, Error, Clone, PartialEq)]
pub enum AcoError {
    /// A parameter is outside its valid domain.
    #[error("invalid parameter `{name}`: {reason}")]
    InvalidParameter {
        /// Name of the offending parameter.
        name: &'static str,
        /// Human readable explanation.
        reason: String,
    },

    /// The problem instance cannot be solved (e.g. fewer than 2 nodes).
    #[error("invalid instance: {0}")]
    InvalidInstance(String),
}

/// Convenience result alias.
pub type AcoResult<T> = Result<T, AcoError>;

impl AcoError {
    pub(crate) fn param(name: &'static str, reason: impl Into<String>) -> Self {
        Self::InvalidParameter {
            name,
            reason: reason.into(),
        }
    }
}
