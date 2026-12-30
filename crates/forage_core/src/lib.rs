//! Ant colony foraging simulation.
//!
//! Ants leave the nest, wander, find food and bring it back, laying a pheromone
//! trail that others follow. They remember where the nest is by adding up their own
//! moves (path integration). More ants per minute fit on short paths, so their
//! trails get stronger and the colony converges on them.
//!
//! Distances are in millimetres and times in seconds.
//!
//! The crate has no GUI dependency and is deterministic for a given seed.
//!
//! ```
//! use forage_core::{AntParams, ClimateParams, ColonyParams, ForageParams, Map, PheromoneParams, Simulation};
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
//!         count: 50, forager_share: 0.2, scout_rate: 60.0, recruits: 0.4,
//!         recruitment_time: 60.0, drink_time: 60.0, unload_time: 60.0, full_loads: 2.0, start_fullness: 0.0,
//!         full_exits: 0.18, longest_unload: 600.0, digestion_days: 4.0, speed: 25.0, turn_rate_deg: 340.0,
//!         compass_rate_deg: 100.0, wander_deg: 30.0, sensor_angle_deg: 45.0,
//!         sensor_distance: 10.0, path_error: 10.0, ignore_trail: 0.13, recall_first: 0.746,
//!         accepted_half: 0.45, accepted_power: 1.44, usual_sugar: 1.0, recall_third: 0.953, route_step: 15.0, route_sight: 150.0, route_patience: 15.0,
//!         contact_time: 0.45, contact_distance: 4.0, crowded_marks: 0.55, push_chance: 0.57, push_width: 8.0, drinking_space: 2.0, place_tries: 2, turned_home: 0.47, u_turn_rate: 0.5,
//!         u_turn_time: 1.5, give_up_time: 60.0,
//!     },
//!     pheromones: PheromoneParams {
//!         deposit: 3.0, sugar_effect: 0.43, poor_sugar: 0.1, rich_sugar: 1.0,
//!         start_ratio: 22.0, far_ratio: 4.0, near: 200.0, far: 1000.0, outbound: 0.41,
//!         silent_share: 0.3, crowding: 30.0, threshold: 0.5, choice_offset: 1.0, choice_power: 2.0, lifetime: 2820.0, diffusion: 0.0,
//!     },
//!     climate: ClimateParams {
//!         temperature: 25.0, reference: 25.0, quickening: 1.8, coldest: 5.0, best_from: 26.0,
//!         best_to: 30.0, hottest: 42.0, day_night: false, swing: 6.0, hottest_hour: 15.0,
//!         start_hour: 8.0,
//!     },
//!     colony: ColonyParams {
//!         lifespan_days: 550.0, outside_risk: 3.0, eggs_per_day: 20.0, brood_days: 35.0,
//!     },
//! };
//! let mut sim = Simulation::new(map, 4.0, params, Some(7)).unwrap();
//! for _ in 0..60 {
//!     sim.step(1.0 / 60.0);
//! }
//! assert_eq!(sim.ants().len(), 10);
//! ```

pub mod ant;
pub mod behavior;
pub mod climate;
mod contacts;
mod demography;
pub mod edit;
pub mod error;
pub mod grid;
pub mod hunger;
pub mod map;
pub mod memory;
pub mod params;
pub mod pheromone;
mod push;
pub mod simulation;
pub mod world;

pub use ant::{Ant, AntState, KnownFood};
pub use behavior::{trail_response, u_turn_rate};
pub use edit::Edit;
pub use error::{ForageError, ForageResult};
pub use glam::Vec2;
pub use grid::Grid;
pub use hunger::{eagerness, unload_time};
pub use map::{FoodSpec, Map, NestSpec, Shape};
pub use memory::recall_chance;
pub use params::{AntParams, ClimateParams, ColonyParams, ForageParams, PheromoneParams};
pub use pheromone::PheromoneField;
pub use simulation::{PastRun, Simulation, Stats};
pub use world::{FoodSource, Nest, World};

/// Random number generator used everywhere in the crate (seedable, reproducible).
pub type SimRng = rand::rngs::StdRng;
