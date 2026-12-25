//! Simulation resources and states.

use aco_core::{AcoResult, Colony, ColonyParams, InstanceConfig, InstanceGenerator, SimRng};
use bevy::prelude::*;
use rand::SeedableRng;

/// Whether the colony is advancing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, States)]
pub enum SimPhase {
    /// Waiting for the user.
    #[default]
    Paused,
    /// Advancing at the configured speed.
    Running,
    /// `max_iterations` reached; only reset or a new instance restarts it.
    Finished,
}

/// The running colony and its clock.
#[derive(Resource, Debug)]
pub struct Simulation {
    colony: Colony,
    generator: InstanceConfig,
    instance_rng: SimRng,
    instance_generation: u64,
    speed: f64,
    accumulator: f64,
}

impl Simulation {
    /// Generates the first instance and builds the colony.
    ///
    /// Instances are drawn from a generator seeded with the colony seed, so a
    /// fixed seed reproduces the whole sequence of instances too.
    pub fn new(generator: InstanceConfig, params: ColonyParams, speed: f64) -> AcoResult<Self> {
        let seed = params.seed.unwrap_or_else(rand::random);
        let mut instance_rng = SimRng::seed_from_u64(seed);
        let instance = generator.generate(&mut instance_rng)?;
        Ok(Self {
            colony: Colony::new(instance, params)?,
            generator,
            instance_rng,
            instance_generation: 0,
            speed,
            accumulator: 0.0,
        })
    }

    /// The colony.
    pub fn colony(&self) -> &Colony {
        &self.colony
    }

    /// Mutable access to the colony.
    pub fn colony_mut(&mut self) -> &mut Colony {
        &mut self.colony
    }

    /// Incremented every time new cities are generated.
    pub fn instance_generation(&self) -> u64 {
        self.instance_generation
    }

    /// Current speed, in steps per second.
    pub fn speed(&self) -> f64 {
        self.speed
    }

    /// Sets the speed, in steps per second.
    pub fn set_speed(&mut self, speed: f64) {
        self.speed = speed;
    }

    /// The city generator in use.
    pub fn layout(&self) -> &InstanceConfig {
        &self.generator
    }

    /// Switches to another city generator and generates new cities with it.
    /// On error the previous generator is kept.
    pub fn set_layout(&mut self, layout: InstanceConfig) -> AcoResult<()> {
        layout.validate()?;
        let previous = std::mem::replace(&mut self.generator, layout);
        self.new_instance()
            .inspect_err(|_| self.generator = previous)
    }

    /// Generates new cities and rebuilds the colony with the current parameters.
    pub fn new_instance(&mut self) -> AcoResult<()> {
        let instance = self.generator.generate(&mut self.instance_rng)?;
        self.colony = Colony::new(instance, self.colony.params().clone())?;
        self.instance_generation += 1;
        self.accumulator = 0.0;
        Ok(())
    }

    /// Restarts the colony on the same cities.
    pub fn reset(&mut self) {
        self.colony.reset();
        self.accumulator = 0.0;
    }

    /// Adds `seconds` of running time; returns how many whole steps are due,
    /// capped at `max_steps`. Time beyond the cap is dropped.
    pub fn advance_clock(&mut self, seconds: f64, max_steps: u32) -> u32 {
        self.accumulator += seconds * self.speed;
        let due = self.accumulator.floor();
        if due > f64::from(max_steps) {
            self.accumulator = self.accumulator.fract();
            max_steps
        } else {
            self.accumulator -= due;
            // `due` is a non-negative integer below `max_steps` here.
            due as u32
        }
    }

    /// Fraction of the next step already elapsed, in `[0, 1)`.
    pub fn clock_fraction(&self) -> f32 {
        self.accumulator as f32
    }
}

/// How far the step currently on screen has progressed, in `[0, 1]`.
///
/// The renderer animates ants along their last move with this value.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct StepProgress(pub f32);
