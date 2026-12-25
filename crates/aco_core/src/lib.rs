//! Ant Colony Optimization for the symmetric Euclidean travelling salesman problem.
//!
//! The crate has no GUI dependency and is deterministic for a given seed.
//!
//! ```
//! use aco_core::{Colony, ColonyParams, InstanceConfig, InstanceGenerator, SimRng, VariantConfig};
//! use rand::SeedableRng;
//!
//! let mut rng = SimRng::seed_from_u64(7);
//! let instance = InstanceConfig::Circle { count: 8, radius: 10.0 }.generate(&mut rng).unwrap();
//! let params = ColonyParams {
//!     ant_count: 8,
//!     alpha: 1.0,
//!     beta: 2.0,
//!     evaporation: 0.1,
//!     deposit: 1.0,
//!     initial_pheromone: 0.01,
//!     seed: Some(7),
//!     variant: VariantConfig::Acs { q0: 0.9, local_evaporation: 0.1 },
//! };
//! let mut colony = Colony::new(instance, params).unwrap();
//! let report = colony.iterate();
//! assert_eq!(report.stats.iteration, 1);
//! ```

pub mod ant;
pub mod colony;
pub mod error;
pub mod instance;
pub mod params;
pub mod pheromone;
pub mod tour;
pub mod variant;

pub use ant::Ant;
pub use colony::{Colony, IterationReport, IterationStats, StepOutcome};
pub use error::{AcoError, AcoResult};
pub use instance::{Bounds, Instance, InstanceConfig, InstanceGenerator, LayoutKind, Point};
pub use params::ColonyParams;
pub use pheromone::PheromoneMatrix;
pub use tour::Tour;
pub use variant::{AcoVariant, DepositSource, VariantConfig, VariantKind};

/// Random number generator used everywhere in the crate (seedable, reproducible).
pub type SimRng = rand::rngs::StdRng;
