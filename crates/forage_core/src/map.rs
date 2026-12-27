//! Map descriptions (loaded from TOML by the application) and their rasterization.

use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::error::{positive, ForageError, ForageResult};
use crate::grid::Grid;
use crate::world::{FoodSource, Nest, World};

/// A wall shape, in millimetres.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Shape {
    /// Axis-aligned rectangle.
    Rect {
        /// Lower corner.
        min: Vec2,
        /// Upper corner.
        max: Vec2,
    },
    /// Disc.
    Circle {
        /// Centre.
        center: Vec2,
        /// Radius.
        radius: f32,
    },
    /// Thick segment (capsule).
    Segment {
        /// Start point.
        from: Vec2,
        /// End point.
        to: Vec2,
        /// Total thickness.
        width: f32,
    },
    /// Grid of square cells anchored at the world origin, as saved by the editor.
    ///
    /// Each row lists run lengths alternating free and wall cells, starting with
    /// free: `[12, 5, 3]` is 12 free, 5 wall, 3 free. The first row is the top one.
    Cells {
        /// Side of a cell, in millimetres.
        cell_size: f32,
        /// Run lengths of each row, top row first.
        rows: Vec<Vec<u32>>,
    },
}

impl Shape {
    /// Whether `point` lies inside the shape.
    pub fn contains(&self, point: Vec2) -> bool {
        match *self {
            Self::Cells {
                cell_size,
                ref rows,
            } => cells_contain(cell_size, rows, point),
            Self::Rect { min, max } => {
                point.x >= min.x && point.x <= max.x && point.y >= min.y && point.y <= max.y
            }
            Self::Circle { center, radius } => point.distance_squared(center) <= radius * radius,
            Self::Segment { from, to, width } => {
                let along = to - from;
                let length_sq = along.length_squared();
                let t = if length_sq > 0.0 {
                    ((point - from).dot(along) / length_sq).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                point.distance(from + along * t) <= width / 2.0
            }
        }
    }
}

fn cells_contain(cell_size: f32, rows: &[Vec<u32>], point: Vec2) -> bool {
    if point.x < 0.0 || point.y < 0.0 || cell_size <= 0.0 {
        return false;
    }
    let x = (point.x / cell_size) as u64;
    let y = (point.y / cell_size) as usize;
    let Some(row) = rows.len().checked_sub(y + 1).and_then(|r| rows.get(r)) else {
        return false;
    };
    let mut start = 0u64;
    for (i, &run) in row.iter().enumerate() {
        let end = start + u64::from(run);
        if x < end {
            return i % 2 == 1;
        }
        start = end;
    }
    false
}

/// Run lengths of one row of walls (alternating free / wall, starting with free).
fn run_lengths(row: impl Iterator<Item = bool>) -> Vec<u32> {
    let mut runs = Vec::new();
    let mut current = false;
    let mut length = 0u32;
    for wall in row {
        if wall != current {
            runs.push(length);
            current = wall;
            length = 0;
        }
        length += 1;
    }
    if current {
        runs.push(length);
    }
    runs
}

impl Shape {
    /// The walls of `grid` as a single [`Shape::Cells`].
    pub fn from_walls(grid: &Grid<bool>) -> Self {
        let rows = (0..grid.height())
            .rev()
            .map(|y| run_lengths((0..grid.width()).map(|x| *grid.get(x, y))))
            .collect();
        Self::Cells {
            cell_size: grid.cell_size(),
            rows,
        }
    }
}

/// `[nest]` of a map.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NestSpec {
    /// Centre.
    pub position: Vec2,
    /// Radius.
    pub radius: f32,
}

/// `[[food]]` of a map.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoodSpec {
    /// Centre.
    pub position: Vec2,
    /// Radius.
    pub radius: f32,
    /// Units of food.
    pub amount: u32,
    /// Sugar content, in moles per litre; 1 when left out.
    #[serde(default = "default_sugar")]
    pub sugar: f32,
    /// Most ants drinking at once; from its size when left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub places: Option<u32>,
}

/// Sugar content of the food in maps that do not tell it.
fn default_sugar() -> f32 {
    1.0
}

/// A complete map: world size, nest, food sources and walls.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Map {
    /// Display name.
    pub name: String,
    /// World width, in millimetres.
    pub width: f32,
    /// World height, in millimetres.
    pub height: f32,
    /// The nest.
    pub nest: NestSpec,
    /// Food sources.
    #[serde(default)]
    pub food: Vec<FoodSpec>,
    /// Walls.
    #[serde(default)]
    pub walls: Vec<Shape>,
}

impl Map {
    /// A map with no walls and no food, its nest of `nest_radius` in the middle.
    pub fn empty(name: impl Into<String>, width: f32, height: f32, nest_radius: f32) -> Self {
        Self {
            name: name.into(),
            width,
            height,
            nest: NestSpec {
                position: Vec2::new(width, height) / 2.0,
                radius: nest_radius,
            },
            food: Vec::new(),
            walls: Vec::new(),
        }
    }

    /// Rasterizes the map on a grid of `cell_size` and checks it is playable.
    ///
    /// A cell is a wall when its centre lies inside any wall shape.
    pub fn build(&self, cell_size: f32) -> ForageResult<World> {
        positive("world.cell_size", cell_size)?;
        positive("map.width", self.width)?;
        positive("map.height", self.height)?;
        positive("map.nest.radius", self.nest.radius)?;
        for shape in &self.walls {
            if let Shape::Cells { cell_size, .. } = shape {
                positive("map.walls.cell_size", *cell_size)?;
            }
        }
        let size = Vec2::new(self.width, self.height);
        let mut walls = Grid::covering(size, cell_size, false);
        for y in 0..walls.height() {
            for x in 0..walls.width() {
                let centre = walls.cell_center(x, y);
                *walls.get_mut(x, y) = self.walls.iter().any(|shape| shape.contains(centre));
            }
        }
        let world = World::new(
            size,
            walls,
            Nest {
                position: self.nest.position,
                radius: self.nest.radius,
                stored: 0,
            },
            self.food
                .iter()
                .map(|f| FoodSource {
                    position: f.position,
                    radius: f.radius,
                    amount: f.amount,
                    capacity: f.amount,
                    sugar: f.sugar,
                    places: f.places,
                    drinking: 0,
                })
                .collect(),
        );
        if world.is_blocked(self.nest.position) {
            return Err(ForageError::InvalidMap(format!(
                "`{}`: the nest centre is inside a wall or outside the world",
                self.name
            )));
        }
        for (i, food) in self.food.iter().enumerate() {
            positive("map.food.radius", food.radius)?;
            positive("map.food.sugar", food.sugar)?;
            if world.is_blocked(food.position) {
                return Err(ForageError::InvalidMap(format!(
                    "`{}`: food source #{i} is inside a wall or outside the world",
                    self.name
                )));
            }
        }
        Ok(world)
    }
}
