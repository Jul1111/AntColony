//! The world: walls, nest and food sources.

use glam::Vec2;

use crate::grid::Grid;

/// The colony's nest.
#[derive(Debug, Clone, PartialEq)]
pub struct Nest {
    /// Centre.
    pub position: Vec2,
    /// Radius: an ant inside it is home.
    pub radius: f32,
    /// Food units brought home.
    pub stored: u64,
}

impl Nest {
    /// Whether `point` is inside the nest.
    pub fn contains(&self, point: Vec2) -> bool {
        point.distance_squared(self.position) <= self.radius * self.radius
    }
}

/// A source of food with a finite amount.
#[derive(Debug, Clone, PartialEq)]
pub struct FoodSource {
    /// Centre.
    pub position: Vec2,
    /// Radius: an ant inside it can pick up food.
    pub radius: f32,
    /// Units left.
    pub amount: u32,
    /// Units at the start.
    pub capacity: u32,
    /// Sugar content, in moles per litre.
    pub sugar: f32,
    /// Most ants drinking at once; from its size when `None`.
    pub places: Option<u32>,
    /// Ants drinking now.
    pub drinking: u32,
}

impl FoodSource {
    /// Share of the food left, in `[0, 1]`.
    pub fn fill_ratio(&self) -> f32 {
        if self.capacity == 0 {
            0.0
        } else {
            self.amount as f32 / self.capacity as f32
        }
    }

    /// Share of its places taken by the ants drinking, 0 to 1, when each ant takes `space`
    /// millimetres of its edge (0 for no limit).
    pub fn crowding(&self, space: f32) -> f32 {
        let places = match self.places {
            Some(places) => places,
            None if space > 0.0 => ((std::f32::consts::TAU * self.radius / space) as u32).max(1),
            None => return 0.0,
        };
        (self.drinking as f32 / places.max(1) as f32).min(1.0)
    }

    /// Whether no other ant can drink, see [`FoodSource::crowding`].
    pub fn is_full(&self, space: f32) -> bool {
        self.crowding(space) >= 1.0
    }

    /// Whether `point` is inside the source.
    pub fn contains(&self, point: Vec2) -> bool {
        point.distance_squared(self.position) <= self.radius * self.radius
    }
}

/// Everything ants interact with, except pheromones.
#[derive(Debug, Clone, PartialEq)]
pub struct World {
    size: Vec2,
    walls: Grid<bool>,
    /// The nest.
    pub nest: Nest,
    /// Food sources still holding food.
    pub food: Vec<FoodSource>,
}

impl World {
    /// Assembles a world. Walls must cover `size` (see [`Grid::covering`]).
    pub fn new(size: Vec2, walls: Grid<bool>, nest: Nest, food: Vec<FoodSource>) -> Self {
        Self {
            size,
            walls,
            nest,
            food,
        }
    }

    /// World size, in millimetres.
    pub fn size(&self) -> Vec2 {
        self.size
    }

    /// The wall grid.
    pub fn walls(&self) -> &Grid<bool> {
        &self.walls
    }

    /// Whether `point` is inside the nest or a food source.
    pub fn is_protected(&self, point: Vec2) -> bool {
        self.nest.contains(point) || self.food.iter().any(|f| f.contains(point))
    }

    /// Sets the given wall cells; when `wall` is true, cells covering the nest or a
    /// food source are skipped. Returns the cells that changed.
    pub fn set_walls(&mut self, cells: &[(usize, usize)], wall: bool) -> Vec<(usize, usize)> {
        let mut changed = Vec::new();
        for &(x, y) in cells {
            if *self.walls.get(x, y) == wall {
                continue;
            }
            if wall && self.is_protected(self.walls.cell_center(x, y)) {
                continue;
            }
            *self.walls.get_mut(x, y) = wall;
            changed.push((x, y));
        }
        changed
    }

    /// Replaces every wall by those of `walls`, a grid of the same size. Returns the
    /// cells that became walls, or `None` when nothing changed.
    pub(crate) fn replace_walls(&mut self, walls: &Grid<bool>) -> Option<Vec<(usize, usize)>> {
        if self.walls == *walls {
            return None;
        }
        let mut new_walls = Vec::new();
        for y in 0..walls.height() {
            for x in 0..walls.width() {
                if *walls.get(x, y) && !self.walls.get(x, y) {
                    new_walls.push((x, y));
                }
            }
        }
        self.walls.clone_from(walls);
        Some(new_walls)
    }

    /// Index of the food source containing `point`, empty or not.
    pub fn food_source_at(&self, point: Vec2) -> Option<usize> {
        self.food.iter().position(|source| source.contains(point))
    }

    /// Whether `point` is blocked: inside a wall or outside the world.
    pub fn is_blocked(&self, point: Vec2) -> bool {
        let outside =
            point.x < 0.0 || point.y < 0.0 || point.x >= self.size.x || point.y >= self.size.y;
        outside || self.walls.at(point).copied().unwrap_or(true)
    }

    /// Index of a food source containing `point` that still holds food.
    pub fn food_at(&self, point: Vec2) -> Option<usize> {
        self.food
            .iter()
            .position(|source| source.amount > 0 && source.contains(point))
    }

    /// Takes one unit from source `index`. Returns false when it was empty.
    pub fn take_food(&mut self, index: usize) -> bool {
        match self.food.get_mut(index) {
            Some(source) if source.amount > 0 => {
                source.amount -= 1;
                true
            }
            _ => false,
        }
    }

    /// Removes exhausted sources.
    pub fn remove_empty_food(&mut self) {
        self.food.retain(|source| source.amount > 0);
    }

    /// Food units left in every source.
    pub fn food_remaining(&self) -> u64 {
        self.food.iter().map(|s| u64::from(s.amount)).sum()
    }
}
