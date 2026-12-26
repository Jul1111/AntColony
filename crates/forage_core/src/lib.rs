//! Ant colony foraging simulation.
//!
//! Ants leave the nest, wander, find food and bring it back. Searching ants lay
//! *home* pheromone and follow *food* pheromone; carrying ants do the opposite.
//! Deposits fade with the time since the ant left its last source, so trails on
//! short paths end up stronger and the colony converges on them.
//!
//! Distances are in millimetres and times in seconds.
//!
//! The crate has no GUI dependency and is deterministic for a given seed.
//!
//! ```
//! use forage_core::{AntParams, ForageParams, Map, PheromoneParams, Simulation};
//!
//! let map: Map = toml::from_str(r#"
//!     name = "Tiny"
//!     width = 200.0
//!     height = 100.0
//!     nest = { position = [20.0, 50.0], radius = 10.0 }
//!     food = [{ position = [180.0, 50.0], radius = 10.0, amount = 50 }]
//! "#).unwrap();
//! let params = ForageParams {
//!     ants: AntParams {
//!         count: 50, spawn_per_second: 50.0, speed: 40.0, turn_rate_deg: 360.0,
//!         wander_deg: 90.0, sensor_angle_deg: 35.0, sensor_distance: 8.0,
//!         bounce_spread_deg: 45.0, give_up_time: 60.0,
//!     },
//!     pheromones: PheromoneParams { deposit: 1.0, decay_time: 20.0, lifetime: 20.0, diffusion: 0.0 },
//! };
//! let mut sim = Simulation::new(map, 4.0, params, Some(7)).unwrap();
//! for _ in 0..60 {
//!     sim.step(1.0 / 60.0);
//! }
//! assert_eq!(sim.ants().len(), 50);
//! ```

pub mod ant;
pub mod behavior;
pub mod edit;
pub mod error;
pub mod grid;
pub mod map;
pub mod params;
pub mod pheromone;
pub mod simulation;
pub mod world;

pub use ant::{Ant, AntState};
pub use edit::Edit;
pub use error::{ForageError, ForageResult};
pub use glam::Vec2;
pub use grid::Grid;
pub use map::{FoodSpec, Map, NestSpec, Shape};
pub use params::{AntParams, ForageParams, PheromoneParams};
pub use pheromone::{Pheromone, PheromoneField};
pub use simulation::{Simulation, Stats};
pub use world::{FoodSource, Nest, World};

/// Random number generator used everywhere in the crate (seedable, reproducible).
pub type SimRng = rand::rngs::StdRng;
