//! The simulation: world, ants and trails advanced in fixed steps.

use std::collections::VecDeque;

use glam::Vec2;
use rand::{RngExt, SeedableRng};

use crate::ant::{Ant, AntState, KnownFood};
use crate::behavior::{deposit, steer, walk};
use crate::climate;
use crate::contacts::{fade, marks_left, Contacts};
use crate::demography::Demography;
use crate::edit::Edit;
use crate::error::{positive, ForageError, ForageResult};
use crate::hunger::{self, eagerness, unload_time, Stores};
use crate::map::{FoodSpec, Map, NestSpec, Shape};
use crate::params::ForageParams;
use crate::pheromone::PheromoneField;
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
    /// Workers in the nest.
    pub resting: usize,
    /// Workers born since the start.
    pub born: u64,
    /// Workers dead since the start.
    pub died: u64,
    /// Eggs, larvae and pupae.
    pub brood: u64,
}

impl Stats {
    /// Ants out of the nest.
    pub fn outside(&self) -> usize {
        self.searching + self.carrying + self.homing
    }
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
    /// `base` as it was when the map was loaded or saved.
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
    /// The foragers.
    ants: Vec<Ant>,
    trail: PheromoneField,
    rng: SimRng,
    time: f64,
    /// Chance per second that recruitment makes a waiting forager leave.
    recruitment: f32,
    /// How full the colony is, 0 to 1.
    fullness: f64,
    stores: Stores,
    demography: Demography,
    /// Id of the next ant.
    next_id: u32,
    contacts: Contacts,
}

/// A run put aside by [`Simulation::set_aside`].
#[derive(Debug)]
pub struct PastRun {
    seed: u64,
    world: World,
    ants: Vec<Ant>,
    trail: PheromoneField,
    rng: SimRng,
    time: f64,
    recruitment: f32,
    fullness: f64,
    stores: Stores,
    next_id: u32,
    demography: Demography,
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
        let fullness = hunger::at_start(&params.ants);
        let stores = Stores::at_start(&params.ants);
        let demography = Demography::new(&params, seed);
        Ok(Self {
            trail: PheromoneField::new(world.size(), cell_size),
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
            recruitment: 0.0,
            fullness,
            stores,
            demography,
            next_id: 0,
            contacts: Contacts::default(),
        })
    }

    /// Restarts from the edited map: ants in the nest, no pheromone, full food, same seed.
    pub fn reset(&mut self) {
        self.world = self.base.clone();
        self.trail.clear();
        self.ants.clear();
        self.rng = SimRng::seed_from_u64(self.seed);
        self.time = 0.0;
        self.recruitment = 0.0;
        self.fullness = hunger::at_start(&self.params.ants);
        self.stores = Stores::at_start(&self.params.ants);
        self.demography = Demography::new(&self.params, self.seed);
        self.next_id = 0;
    }

    /// Restarts like [`Simulation::reset`]; the run that ends can go on later, see
    /// [`Simulation::resume`].
    pub fn set_aside(&mut self) -> PastRun {
        let trail = PheromoneField::new(self.world.size(), self.cell_size);
        let run = PastRun {
            seed: self.seed,
            world: std::mem::replace(&mut self.world, self.base.clone()),
            ants: std::mem::take(&mut self.ants),
            trail: std::mem::replace(&mut self.trail, trail),
            rng: std::mem::replace(&mut self.rng, SimRng::seed_from_u64(self.seed)),
            time: self.time,
            recruitment: self.recruitment,
            fullness: self.fullness,
            stores: self.stores,
            next_id: self.next_id,
            demography: std::mem::replace(
                &mut self.demography,
                Demography::new(&self.params, self.seed),
            ),
        };
        self.reset();
        run
    }

    /// Goes on with a run set aside, in place of the current one, with the current
    /// parameters. The map must not have been edited since then.
    pub fn resume(&mut self, run: PastRun) {
        self.seed = run.seed;
        self.world = run.world;
        self.ants = run.ants;
        self.demography = run.demography;
        self.next_id = run.next_id;
        self.ants.truncate(self.foragers());
        self.trail = run.trail;
        self.rng = run.rng;
        self.time = run.time;
        self.recruitment = run.recruitment;
        self.fullness = run.fullness;
        self.stores = run.stores;
        self.walls_revision += 1;
    }

    /// Restarts like [`Simulation::reset`], with `seed` (drawn when `None`) from now on.
    pub fn reset_with_seed(&mut self, seed: Option<u64>) {
        self.seed = seed.unwrap_or_else(rand::random);
        self.reset();
    }

    /// Drops the edits made since the map was loaded or saved, and restarts.
    pub fn revert_map(&mut self) {
        self.base = self.saved.clone();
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

    /// Puts food in the running world only: it is not an edit of the map, and
    /// [`Simulation::reset`] takes it away.
    pub fn bring_food(&mut self, food: &FoodSpec) -> ForageResult<()> {
        let source = self.new_source(food)?;
        self.world.food.push(source);
        Ok(())
    }

    /// The full source that `food` describes, if it can be put in the running world.
    fn new_source(&self, food: &FoodSpec) -> ForageResult<FoodSource> {
        positive("food radius", food.radius)?;
        positive("food sugar", food.sugar)?;
        if food.amount == 0 {
            return Err(ForageError::InvalidEdit("food amount must be > 0".into()));
        }
        if self.world.is_blocked(food.position) {
            return Err(ForageError::InvalidEdit(
                "food must be placed outside walls".into(),
            ));
        }
        Ok(FoodSource {
            position: food.position,
            radius: food.radius,
            amount: food.amount,
            capacity: food.amount,
            sugar: food.sugar,
            places: food.places,
            drinking: 0,
        })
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
                    self.trail.clear_cells(&changed);
                    self.free_trapped_ants();
                }
            }
            Edit::AddFood {
                position,
                radius,
                amount,
                sugar,
                places,
            } => {
                let source = self.new_source(&FoodSpec {
                    position,
                    radius,
                    amount,
                    sugar,
                    places,
                })?;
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
                self.move_nest(position);
                self.base.nest.position = position;
            }
            Edit::ErasePheromones { center, radius } => {
                let cells = self.trail.grid().cells_in_disc(center, radius);
                self.trail.clear_cells(&cells);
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
        self.move_nest(target.nest.position);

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
            self.trail.clear_cells(&new_walls);
            self.free_trapped_ants();
        }
        self.base = target;
    }

    /// Moves the nest and the ants in it. Its edge may lie in a wall or out of the
    /// world: the ants that would stand there go to its centre.
    fn move_nest(&mut self, position: Vec2) {
        let moved = position - self.world.nest.position;
        self.world.nest.position = position;
        for ant in &mut self.ants {
            if ant.state == AntState::Resting {
                ant.position += moved;
                if self.world.is_blocked(ant.position) {
                    ant.position = position;
                }
                ant.home = position - ant.position;
                ant.previous.0 = ant.position;
            }
        }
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
                let free = walls.cell_center(fx, fy);
                ant.integrate(free - ant.position);
                ant.position = free;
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
                    sugar: f.sugar,
                    places: f.places,
                })
                .collect(),
            walls: if base.walls().cells().iter().any(|&w| w) {
                vec![Shape::from_walls(base.walls())]
            } else {
                Vec::new()
            },
        }
    }

    /// Whether walls, food or the nest were edited since the map was loaded
    /// or saved ([`Simulation::mark_saved`]).
    pub fn has_unsaved_edits(&self) -> bool {
        self.base != self.saved
    }

    /// Records that [`Simulation::edited_map`] was saved as `name`: it becomes
    /// [`Simulation::map`].
    pub fn mark_saved(&mut self, name: impl Into<String>) {
        self.map = self.edited_map(name);
        self.saved = self.base.clone();
    }

    /// Incremented whenever walls change (edits, map revert): redraw them when it moves.
    pub fn walls_revision(&self) -> u64 {
        self.walls_revision
    }

    /// Applies new parameters. Extra ants are removed when the count drops.
    pub fn set_params(&mut self, params: ForageParams) -> ForageResult<()> {
        params.validate()?;
        self.params = params;
        self.ants.truncate(self.foragers());
        Ok(())
    }

    /// Advances the simulation by `dt` seconds.
    pub fn step(&mut self, dt: f32) {
        self.settle();
        let temperature = self.temperature();
        let mut params = climate::adapt(&self.params, temperature);
        params.ants.count = self.workers();
        let params = &params;
        self.demography
            .update(&mut self.ants, self.fullness, params, dt);
        let Self {
            world,
            ants,
            trail,
            rng,
            recruitment,
            fullness,
            stores,
            contacts,
            ..
        } = self;
        *recruitment *= (-dt / params.ants.recruitment_time).exp();
        let leaving = params.ants.scout_rate / 3600.0 + *recruitment;
        *fullness = hunger::digest(*fullness, &params.ants, dt);
        stores.digest(&params.ants, dt);
        let eager = eagerness(*fullness as f32, &params.ants)
            * climate::activity(temperature, &params.climate);
        let leaves = 1.0 - (-leaving * eager * dt).exp();
        let pheromones = &params.pheromones;
        // Marks do not depend on the length of the step: they are for a whole cell.
        let crossed = params.ants.speed * dt / self.cell_size;
        count_drinkers(world, ants);
        if params.ants.contact_time > 0.0 {
            contacts.update(ants, world, &params.ants, dt, rng);
        }
        for ant in ants.iter_mut() {
            ant.previous = (ant.position, ant.heading);
            if ant.pause > 0.0 {
                ant.pause -= dt;
                if ant.pause <= 0.0 && ant.state == AntState::Resting {
                    leave_unloaded(ant, params, recruitment, eager, rng);
                }
                continue;
            }
            if ant.state == AntState::Resting {
                if rng.random::<f32>() < leaves {
                    ant.start(AntState::Searching);
                    ant.memory.recall(false, &params.ants, rng.random());
                }
                continue;
            }
            ant.elapsed += dt;
            if ant.halt > 0.0 {
                ant.halt -= dt;
                continue;
            }
            steer(ant, trail, world, params, dt, rng);
            walk(ant, world, params, dt, rng);
            crate::push::follow(ant);
            if ant.state == AntState::Searching {
                ant.memory.record(ant.position, world, &params.ants);
            }
            let laid = deposit(ant, trail.sample(ant.position), params);
            trail.add(
                ant.position,
                laid * marks_left(ant.contacts, &params.ants) * crossed,
            );
            ant.contacts = fade(ant.contacts, params.ants.speed * dt);
            interact(ant, world, params, (fullness, stores), rng);
            if ant.state == AntState::Resting && ant.pause <= 0.0 && ant.food.is_some() {
                leave_unloaded(ant, params, recruitment, eager, rng);
            }
        }
        trail.evaporate(pheromones.lifetime, dt);
        trail.diffuse(pheromones.diffusion, dt, world.walls());
        world.remove_empty_food();
        self.time += f64::from(dt);
    }

    /// Workers alive.
    pub fn workers(&self) -> usize {
        self.demography.workers(self.params.ants.count)
    }

    /// Workers alive that go out for food.
    fn foragers(&self) -> usize {
        self.params.ants.foragers_among(self.workers())
    }

    /// Adds the missing foragers, waiting in the nest.
    fn settle(&mut self) {
        let foragers = self.foragers();
        let ants = &self.params.ants;
        while self.ants.len() < foragers {
            let nest = &self.world.nest;
            let angle = self.rng.random_range(0.0..std::f32::consts::TAU);
            let distance = nest.radius * self.rng.random::<f32>().sqrt();
            let mut position = nest.position + Vec2::from_angle(angle) * distance;
            if self.world.is_blocked(position) {
                position = nest.position;
            }
            let mut ant = Ant::new(position, angle, nest.position);
            ant.id = self.next_id;
            self.next_id += 1;
            ant.state = AntState::Resting;
            ant.ignores_trail = self.rng.random::<f32>() < ants.ignore_trail;
            self.ants.push(ant);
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

    /// The trail laid by ants bringing food home.
    pub fn trail(&self) -> &PheromoneField {
        &self.trail
    }

    /// Trail levels that `ant` takes into account at its left and right antennae; none in
    /// the nest, nor on the trips during which it ignores trails.
    pub fn smell(&self, ant: &Ant) -> (f32, f32) {
        if ant.state == AntState::Resting {
            return (0.0, 0.0);
        }
        crate::behavior::smell(ant, &self.trail, &self.world, &self.params.ants)
    }

    /// How full the crop of `ant` is, 0 to 1: it fills while the ant drinks, and is emptied
    /// in the nest.
    pub fn crop(&self, ant: &Ant) -> f32 {
        if ant.state != AntState::Carrying {
            return 0.0;
        }
        let whole = self.params.ants.drink_time;
        if whole > 0.0 {
            (1.0 - ant.pause / whole).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    /// Current parameters.
    pub fn params(&self) -> &ForageParams {
        &self.params
    }

    /// The map the simulation was built from, or the last one saved.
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

    /// Current temperature, in °C.
    pub fn temperature(&self) -> f32 {
        climate::temperature(self.time, &self.params.climate)
    }

    /// Current hour of the day, 0 to 24.
    pub fn hour(&self) -> f32 {
        climate::hour(self.time, &self.params.climate)
    }

    /// How full the colony is, from 0 (starved) to 1.
    pub fn fullness(&self) -> f32 {
        self.fullness as f32
    }

    /// Current counters.
    pub fn stats(&self) -> Stats {
        let count = |state| self.ants.iter().filter(|a| a.state == state).count();
        let outside = self.ants.len() - count(AntState::Resting);
        Stats {
            delivered: self.world.nest.stored,
            remaining: self.world.food_remaining(),
            searching: count(AntState::Searching),
            carrying: count(AntState::Carrying),
            homing: count(AntState::Homing),
            resting: self.workers().saturating_sub(outside),
            born: self.demography.born,
            died: self.demography.died,
            brood: self.demography.brood as u64,
        }
    }
}

/// An ant that has unloaded recruits others. It goes back to its food source, or waits
/// in the nest if it is not `eager` enough (0 to 1).
fn leave_unloaded(
    ant: &mut Ant,
    params: &ForageParams,
    recruitment: &mut f32,
    eager: f32,
    rng: &mut SimRng,
) {
    let Some(food) = ant.food else { return };
    if eager >= 1.0 || rng.random::<f32>() < eager {
        ant.start(AntState::Searching);
        ant.memory.recall(false, &params.ants, rng.random());
    }
    let ants = &params.ants;
    let roused = ants.recruits * params.pheromones.sugar_factor(food.sugar);
    *recruitment += roused / (ants.foragers().max(1) as f32 * ants.recruitment_time);
}

/// Picks up food, delivers it, or gives up, depending on the ant's state.
fn interact(
    ant: &mut Ant,
    world: &mut World,
    params: &ForageParams,
    (fullness, stores): (&mut f64, &mut Stores),
    rng: &mut SimRng,
) {
    match ant.state {
        AntState::Resting => {}
        AntState::Searching => {
            let found = world.food_at(ant.position);
            // Each time it gets to a source, it tries a few places, which other ants may have
            // taken, then tastes the food unless it drank the same on its last trip.
            let refused = found.is_some_and(|i| {
                let food = &world.food[i];
                if ant.refused == Some(food.position) {
                    return true;
                }
                let crowding = food.crowding(params.ants.drinking_space);
                let taken = crowding > 0.0
                    && rng.random::<f32>() < crowding.powi(params.ants.place_tries as i32);
                let known = ant.food.is_some_and(|known| known.sugar == food.sugar);
                let refuses = taken
                    || !known
                        && rng.random::<f32>()
                            >= params.ants.acceptance(food.sugar, stores.sugar());
                if refuses {
                    ant.turned_away |= taken;
                    ant.refused = Some(food.position);
                    ant.ignores_trail = true;
                    ant.memory.stop();
                    // It still knows the way, for a later trip.
                    if taken && rng.random::<f32>() < params.ants.turned_home {
                        ant.turn_back_as(AntState::Homing);
                    }
                }
                refuses
            });
            if let (Some(index), false) = (found, refused) {
                let FoodSource {
                    position,
                    radius,
                    sugar,
                    ..
                } = world.food[index];
                if world.take_food(index) {
                    world.food[index].drinking += 1;
                    ant.food = Some(KnownFood {
                        sugar,
                        distance: ant.home.length(),
                    });
                    ant.silent = rng.random::<f32>() < params.pheromones.silent_share;
                    ant.memory
                        .learn(ant.position, position, radius, &params.ants);
                    ant.turn_back_as(AntState::Carrying);
                    ant.memory.recall(true, &params.ants, rng.random());
                    ant.pause = params.ants.drink_time;
                }
            } else if ant.elapsed > params.ants.give_up_time {
                ant.food = None;
                ant.memory.forget();
                ant.start(AntState::Homing);
            }
        }
        AntState::Carrying | AntState::Homing => {
            if world.nest.contains(ant.position) {
                if ant.state == AntState::Carrying {
                    world.nest.stored += 1;
                    ant.pause = unload_time(*fullness as f32, &params.ants);
                    *fullness = hunger::feed(*fullness, &params.ants);
                    if let Some(food) = ant.food {
                        stores.add(food.sugar);
                    }
                }
                ant.turn_back_as(AntState::Resting);
                // The nest is a known place: past errors are forgotten.
                ant.home = world.nest.position - ant.position;
                ant.ignores_trail = rng.random::<f32>() < params.ants.ignore_trail;
                ant.silent = rng.random::<f32>() < params.pheromones.silent_share;
            }
        }
    }
}

/// Counts the ants drinking at each food source.
fn count_drinkers(world: &mut World, ants: &[Ant]) {
    for source in &mut world.food {
        source.drinking = 0;
    }
    for ant in ants.iter().filter(|a| a.is_drinking()) {
        if let Some(index) = world.food_source_at(ant.position) {
            world.food[index].drinking += 1;
        }
    }
}

/// Removes from `sources` the first one at the same place, of the same size,
/// capacity and sugar content as `wanted`, whatever it still holds.
fn take_same(sources: &mut Vec<FoodSource>, wanted: &FoodSource) -> Option<FoodSource> {
    let index = sources.iter().position(|s| {
        s.position == wanted.position
            && s.radius == wanted.radius
            && s.capacity == wanted.capacity
            && s.sugar == wanted.sugar
            && s.places == wanted.places
    })?;
    Some(sources.remove(index))
}
