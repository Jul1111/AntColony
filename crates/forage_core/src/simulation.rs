//! The simulation: world, ants and pheromone fields advanced in fixed steps.

use glam::Vec2;
use rand::{RngExt, SeedableRng};

use crate::ant::{Ant, AntState};
use crate::behavior::{perceived_target, sense, steer, steer_toward, walk};
use crate::error::{positive, ForageResult};
use crate::map::Map;
use crate::params::ForageParams;
use crate::pheromone::{Pheromone, PheromoneField};
use crate::world::World;
use crate::SimRng;

/// Counters describing the current state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Stats {
    /// Food units brought to the nest.
    pub delivered: u64,
    /// Food units left in the world.
    pub remaining: u64,
    /// Ants looking for food.
    pub searching: usize,
    /// Ants carrying food home.
    pub carrying: usize,
    /// Ants heading home empty-handed.
    pub homing: usize,
}

/// A foraging colony on a map.
#[derive(Debug)]
pub struct Simulation {
    map: Map,
    cell_size: f32,
    seed: u64,
    params: ForageParams,
    world: World,
    ants: Vec<Ant>,
    home: PheromoneField,
    food: PheromoneField,
    rng: SimRng,
    time: f64,
    spawn_budget: f32,
}

impl Simulation {
    /// Builds a simulation on `map`, with pheromone and wall cells of `cell_size`.
    ///
    /// `seed: None` draws one; [`Simulation::reset`] replays the same seed.
    pub fn new(
        map: Map,
        cell_size: f32,
        params: ForageParams,
        seed: Option<u64>,
    ) -> ForageResult<Self> {
        params.validate()?;
        positive("world.cell_size", cell_size)?;
        let world = map.build(cell_size)?;
        let seed = seed.unwrap_or_else(rand::random);
        Ok(Self {
            home: PheromoneField::new(world.size(), cell_size),
            food: PheromoneField::new(world.size(), cell_size),
            rng: SimRng::seed_from_u64(seed),
            map,
            cell_size,
            seed,
            params,
            world,
            ants: Vec::new(),
            time: 0.0,
            spawn_budget: 0.0,
        })
    }

    /// Restarts from the map: no ants, no pheromone, full food, same seed.
    pub fn reset(&mut self) {
        self.world = self
            .map
            .build(self.cell_size)
            .expect("the map was valid at construction");
        self.home.clear();
        self.food.clear();
        self.ants.clear();
        self.rng = SimRng::seed_from_u64(self.seed);
        self.time = 0.0;
        self.spawn_budget = 0.0;
    }

    /// Restarts like [`Simulation::reset`], with `seed` (drawn when `None`) from now on.
    pub fn reset_with_seed(&mut self, seed: Option<u64>) {
        self.seed = seed.unwrap_or_else(rand::random);
        self.reset();
    }

    /// Applies new parameters. Extra ants are removed when the count drops.
    pub fn set_params(&mut self, params: ForageParams) -> ForageResult<()> {
        params.validate()?;
        self.ants.truncate(params.ants.count);
        self.params = params;
        Ok(())
    }

    /// Advances the simulation by `dt` seconds.
    pub fn step(&mut self, dt: f32) {
        self.spawn(dt);
        let Self {
            params,
            world,
            ants,
            home,
            food,
            rng,
            ..
        } = self;
        for ant in ants.iter_mut() {
            if let Some(target) = perceived_target(ant, world, &params.ants) {
                steer_toward(ant, target, &params.ants, dt, rng);
            } else {
                let followed = match ant.state.follows() {
                    Pheromone::Home => &*home,
                    Pheromone::Food => &*food,
                };
                let readings = sense(followed, world, ant, &params.ants);
                steer(ant, readings, &params.ants, dt, rng);
            }
            walk(ant, world, &params.ants, dt, rng);
            interact(ant, world, params);
            if let Some(laid) = ant.state.lays() {
                let field = match laid {
                    Pheromone::Home => &mut *home,
                    Pheromone::Food => &mut *food,
                };
                field.mark(ant.position, params.pheromones.deposit_after(ant.elapsed));
            }
            ant.elapsed += dt;
        }
        let pheromones = &params.pheromones;
        for field in [&mut *home, &mut *food] {
            field.evaporate(pheromones.evaporation, dt);
            field.diffuse(pheromones.diffusion, dt, world.walls());
        }
        world.remove_empty_food();
        self.time += f64::from(dt);
    }

    /// Releases ants from the nest at `spawn_per_second`, up to `count`.
    fn spawn(&mut self, dt: f32) {
        let ants = &self.params.ants;
        self.spawn_budget += ants.spawn_per_second * dt;
        while self.spawn_budget >= 1.0 {
            if self.ants.len() >= ants.count {
                self.spawn_budget = 0.0;
                break;
            }
            self.spawn_budget -= 1.0;
            let nest = &self.world.nest;
            let angle = self.rng.random_range(0.0..std::f32::consts::TAU);
            let distance = nest.radius * self.rng.random::<f32>().sqrt();
            let mut position = nest.position + Vec2::from_angle(angle) * distance;
            if self.world.is_blocked(position) {
                position = nest.position;
            }
            self.ants.push(Ant::new(position, angle));
        }
    }

    /// The world (walls, nest, food).
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Living ants.
    pub fn ants(&self) -> &[Ant] {
        &self.ants
    }

    /// One of the two pheromone fields.
    pub fn field(&self, pheromone: Pheromone) -> &PheromoneField {
        match pheromone {
            Pheromone::Home => &self.home,
            Pheromone::Food => &self.food,
        }
    }

    /// Current parameters.
    pub fn params(&self) -> &ForageParams {
        &self.params
    }

    /// The map the simulation was built from.
    pub fn map(&self) -> &Map {
        &self.map
    }

    /// Seed in use (drawn at construction when none was given).
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Simulated seconds since the last reset.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// Current counters.
    pub fn stats(&self) -> Stats {
        let count = |state| self.ants.iter().filter(|a| a.state == state).count();
        Stats {
            delivered: self.world.nest.stored,
            remaining: self.world.food_remaining(),
            searching: count(AntState::Searching),
            carrying: count(AntState::Carrying),
            homing: count(AntState::Homing),
        }
    }
}

/// Picks up food, delivers it, or gives up, depending on the ant's state.
fn interact(ant: &mut Ant, world: &mut World, params: &ForageParams) {
    match ant.state {
        AntState::Searching => {
            if let Some(index) = world.food_at(ant.position) {
                if world.take_food(index) {
                    ant.turn_back_as(AntState::Carrying);
                }
            } else if ant.elapsed > params.ants.give_up_time {
                ant.state = AntState::Homing;
            }
        }
        AntState::Carrying => {
            if world.nest.contains(ant.position) {
                world.nest.stored += 1;
                ant.turn_back_as(AntState::Searching);
            }
        }
        AntState::Homing => {
            if world.nest.contains(ant.position) {
                ant.turn_back_as(AntState::Searching);
            }
        }
    }
}
