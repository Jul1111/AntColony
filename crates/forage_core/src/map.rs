//! Map descriptions (loaded from TOML by the application) and their rasterization.

use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::error::{positive, ForageError, ForageResult};
use crate::grid::Grid;
use crate::world::{FoodSource, Nest, World};

/// A wall shape, in world units.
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
}

impl Shape {
    /// Whether `point` lies inside the shape.
    pub fn contains(&self, point: Vec2) -> bool {
        match *self {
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
}

/// A complete map: world size, nest, food sources and walls.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Map {
    /// Display name.
    pub name: String,
    /// World width, in world units.
    pub width: f32,
    /// World height, in world units.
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
    /// Rasterizes the map on a grid of `cell_size` and checks it is playable.
    ///
    /// A cell is a wall when its centre lies inside any wall shape.
    pub fn build(&self, cell_size: f32) -> ForageResult<World> {
        positive("world.cell_size", cell_size)?;
        positive("map.width", self.width)?;
        positive("map.height", self.height)?;
        positive("map.nest.radius", self.nest.radius)?;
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
