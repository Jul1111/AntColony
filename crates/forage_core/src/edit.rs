//! Changes made to a running simulation (from the mouse editor).

use glam::Vec2;

/// One change to the world. Applied with `Simulation::apply`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Edit {
    /// Turns the cells within `radius` of `center` into walls (the nest and
    /// food sources are protected).
    PaintWalls {
        /// Brush centre.
        center: Vec2,
        /// Brush radius.
        radius: f32,
    },
    /// Clears the walls within `radius` of `center`.
    EraseWalls {
        /// Brush centre.
        center: Vec2,
        /// Brush radius.
        radius: f32,
    },
    /// Adds a full food source.
    AddFood {
        /// Centre.
        position: Vec2,
        /// Radius.
        radius: f32,
        /// Units of food.
        amount: u32,
        /// Sugar content, in moles per litre.
        sugar: f32,
        /// Most ants drinking at once; from its size when `None`.
        places: Option<u32>,
    },
    /// Removes the food source containing `position`, if any.
    RemoveFood {
        /// A point inside the source.
        position: Vec2,
    },
    /// Moves the nest.
    MoveNest {
        /// New centre.
        position: Vec2,
    },
    /// Clears both pheromone fields within `radius` of `center`.
    ErasePheromones {
        /// Brush centre.
        center: Vec2,
        /// Brush radius.
        radius: f32,
    },
}
