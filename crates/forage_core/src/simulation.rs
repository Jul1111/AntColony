//! The simulation: world, ants and pheromone fields advanced in fixed steps.

use std::collections::VecDeque;

use glam::Vec2;
use rand::{RngExt, SeedableRng};

use crate::ant::{Ant, AntState};
use crate::behavior::{perceived_target, sense, steer, steer_toward, walk};
use crate::edit::Edit;
use crate::error::{positive, ForageError, ForageResult};
use crate::map::{FoodSpec, Map, NestSpec, Shape};
use crate::params::ForageParams;
use crate::pheromone::{Pheromone, PheromoneField};
use crate::world::{FoodSource, World};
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
    /// The world [`Simulation::reset`] restarts from: the map plus every edit.
    base: World,
    /// `base` as it was when the map was loaded, reverted or saved.
    saved: World,
    /// Earlier versions of `base`, latest last, at most `undo_depth`.
    undo: VecDeque<World>,
    /// Undone versions of `base`, next one to restore last.
    redo: Vec<World>,
    undo_depth: usize,
    /// The next edit belongs to the current undo step.
    in_undo_step: bool,
    world: World,
    walls_revision: u64,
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
            base: world.clone(),
            saved: world.clone(),
            undo: VecDeque::new(),
            redo: Vec::new(),
            undo_depth: usize::MAX,
            in_undo_step: false,
            world,
            walls_revision: 0,
            ants: Vec::new(),
            time: 0.0,
            spawn_budget: 0.0,
        })
    }

    /// Restarts from the edited map: no ants, no pheromone, full food, same seed.
    pub fn reset(&mut self) {
        self.world = self.base.clone();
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

    /// Drops every edit and restarts from the original map.
    pub fn revert_map(&mut self) {
        self.base = self
            .map
            .build(self.cell_size)
            .expect("the map was valid at construction");
        self.saved = self.base.clone();
        self.undo.clear();
        self.redo.clear();
        self.walls_revision += 1;
        self.reset();
    }

    /// Applies an edit to the running world and to the world [`Simulation::reset`]
    /// restarts from. It joins the current undo step, see [`Simulation::begin_undo_step`].
    pub fn apply(&mut self, edit: Edit) -> ForageResult<()> {
        let before = self.base.clone();
        self.apply_to_worlds(edit)?;
        if self.base != before {
            if !self.in_undo_step {
                self.undo.push_back(before);
                self.trim_undo();
                self.in_undo_step = true;
            }
            self.redo.clear();
        }
        Ok(())
    }

    fn apply_to_worlds(&mut self, edit: Edit) -> ForageResult<()> {
        match edit {
            Edit::PaintWalls { center, radius } | Edit::EraseWalls { center, radius } => {
                let wall = matches!(edit, Edit::PaintWalls { .. });
                let cells = self.world.walls().cells_in_disc(center, radius);
                let changed = self.world.set_walls(&cells, wall);
                self.base.set_walls(&cells, wall);
                if changed.is_empty() {
                    return Ok(());
                }
                self.walls_revision += 1;
                if wall {
                    self.home.clear_cells(&changed);
                    self.food.clear_cells(&changed);
                    self.free_trapped_ants();
                }
            }
            Edit::AddFood {
                position,
                radius,
                amount,
            } => {
                positive("food radius", radius)?;
                if amount == 0 {
                    return Err(ForageError::InvalidEdit("food amount must be > 0".into()));
                }
                if self.world.is_blocked(position) {
                    return Err(ForageError::InvalidEdit(
                        "food must be placed outside walls".into(),
                    ));
                }
                let source = FoodSource {
                    position,
                    radius,
                    amount,
                    capacity: amount,
                };
                self.world.food.push(source.clone());
                self.base.food.push(source);
            }
            Edit::RemoveFood { position } => {
                if let Some(index) = self.world.food_source_at(position) {
                    self.world.food.remove(index);
                }
                if let Some(index) = self.base.food_source_at(position) {
                    self.base.food.remove(index);
                }
            }
            Edit::MoveNest { position } => {
                if self.world.is_blocked(position) {
                    return Err(ForageError::InvalidEdit(
                        "the nest must be placed outside walls".into(),
                    ));
                }
                self.world.nest.position = position;
                self.base.nest.position = position;
            }
            Edit::ErasePheromones { center, radius } => {
                let cells = self.home.grid().cells_in_disc(center, radius);
                self.home.clear_cells(&cells);
                self.food.clear_cells(&cells);
            }
        }
        Ok(())
    }

    /// The next edits are undone together, separately from the earlier ones
    /// (e.g. every stamp of one brush stroke).
    pub fn begin_undo_step(&mut self) {
        self.in_undo_step = false;
    }

    /// Keeps at most `depth` undo steps (no limit by default).
    pub fn set_undo_depth(&mut self, depth: usize) {
        self.undo_depth = depth;
        self.trim_undo();
    }

    /// Undo steps kept at most.
    pub fn undo_depth(&self) -> usize {
        self.undo_depth
    }

    fn trim_undo(&mut self) {
        while self.undo.len() > self.undo_depth {
            self.undo.pop_front();
        }
    }

    /// Whether [`Simulation::undo`] has something to undo.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Whether [`Simulation::redo`] has something to redo.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Undoes the last step of map edits, without restarting the simulation.
    /// Returns false when there is none.
    pub fn undo(&mut self) -> bool {
        let Some(base) = self.undo.pop_back() else {
            return false;
        };
        self.redo.push(self.base.clone());
        self.restore(base);
        true
    }

    /// Applies again the last undone step. Returns false when there is none.
    pub fn redo(&mut self) -> bool {
        let Some(base) = self.redo.pop() else {
            return false;
        };
        self.undo.push_back(self.base.clone());
        self.restore(base);
        true
    }

    /// Makes `target` the edited map and brings the running world in line with it.
    fn restore(&mut self, target: World) {
        self.in_undo_step = false;
        self.world.nest.position = target.nest.position;

        // Sources present before and after keep what ants left of them; a source
        // they emptied stays gone; a restored one comes back full.
        let mut running = std::mem::take(&mut self.world.food);
        let mut known = self.base.food.clone();
        for source in &target.food {
            let was_known = take_same(&mut known, source).is_some();
            match take_same(&mut running, source) {
                Some(partly_eaten) => self.world.food.push(partly_eaten),
                None if was_known => {}
                None => self.world.food.push(source.clone()),
            }
        }

        let new_walls = self.world.replace_walls(target.walls());
        if let Some(new_walls) = new_walls {
            self.walls_revision += 1;
            self.home.clear_cells(&new_walls);
            self.food.clear_cells(&new_walls);
            self.free_trapped_ants();
        }
        self.base = target;
    }

    /// Moves ants standing in a wall to the centre of the nearest free cell.
    fn free_trapped_ants(&mut self) {
        let walls = self.world.walls();
        for ant in &mut self.ants {
            let Some((x, y)) = walls.cell_at(ant.position) else {
                continue;
            };
            if !walls.get(x, y) {
                continue;
            }
            if let Some((fx, fy)) = walls.nearest_free(x, y) {
                ant.position = walls.cell_center(fx, fy);
            }
        }
    }

    /// The map as edited so far (what [`Simulation::reset`] restarts from), named `name`.
    ///
    /// Walls are saved as one [`Shape::Cells`] block; food sources are full.
    pub fn edited_map(&self, name: impl Into<String>) -> Map {
        let base = &self.base;
        Map {
            name: name.into(),
            width: base.size().x,
            height: base.size().y,
            nest: NestSpec {
                position: base.nest.position,
                radius: base.nest.radius,
            },
            food: base
                .food
                .iter()
                .map(|f| FoodSpec {
                    position: f.position,
                    radius: f.radius,
                    amount: f.capacity,
                })
                .collect(),
            walls: if base.walls().cells().iter().any(|&w| w) {
                vec![Shape::from_walls(base.walls())]
            } else {
                Vec::new()
            },
        }
    }

    /// Whether walls, food or the nest were edited since the map was loaded,
    /// reverted or saved ([`Simulation::mark_saved`]).
    pub fn has_unsaved_edits(&self) -> bool {
        self.base != self.saved
    }

    /// Records that [`Simulation::edited_map`] was saved.
    pub fn mark_saved(&mut self) {
        self.saved = self.base.clone();
    }

    /// Incremented whenever walls change (edits, map revert): redraw them when it moves.
    pub fn walls_revision(&self) -> u64 {
        self.walls_revision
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
            ant.previous = (ant.position, ant.heading);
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
            field.evaporate(pheromones.lifetime, dt);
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

/// Removes from `sources` the first one at the same place, of the same size and
/// capacity as `wanted`, whatever it still holds.
fn take_same(sources: &mut Vec<FoodSource>, wanted: &FoodSource) -> Option<FoodSource> {
    let index = sources.iter().position(|s| {
        s.position == wanted.position && s.radius == wanted.radius && s.capacity == wanted.capacity
    })?;
    Some(sources.remove(index))
}
