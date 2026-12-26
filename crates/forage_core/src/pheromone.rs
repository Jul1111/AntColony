//! Pheromone fields.

use glam::Vec2;

use crate::grid::Grid;

/// Which pheromone an ant lays or follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pheromone {
    /// Laid by searching ants; leads back to the nest.
    Home,
    /// Laid by ants carrying food; leads to food.
    Food,
}

/// Pheromone concentration on a grid.
#[derive(Debug, Clone, PartialEq)]
pub struct PheromoneField {
    grid: Grid<f32>,
    scratch: Vec<f32>,
}

impl PheromoneField {
    /// Creates an empty field covering `world_size`.
    pub fn new(world_size: Vec2, cell_size: f32) -> Self {
        let grid = Grid::covering(world_size, cell_size, 0.0);
        let scratch = vec![0.0; grid.cells().len()];
        Self { grid, scratch }
    }

    /// The underlying grid (for rendering).
    pub fn grid(&self) -> &Grid<f32> {
        &self.grid
    }

    /// Raises the cell containing `position` to at least `level` (ignored outside the grid).
    ///
    /// Marks are not additive: a fresher trace (closer to its source) overrides
    /// an older one, so the field always increases toward the source instead of
    /// peaking where traffic is densest.
    pub fn mark(&mut self, position: Vec2, level: f32) {
        if let Some(cell) = self.grid.at_mut(position) {
            *cell = cell.max(level);
        }
    }

    /// Concentration at `position` (0 outside the grid).
    pub fn sample(&self, position: Vec2) -> f32 {
        self.grid.at(position).copied().unwrap_or(0.0)
    }

    /// Exponential decay: every cell is multiplied by `e^(−dt/lifetime)`.
    pub fn evaporate(&mut self, lifetime: f32, dt: f32) {
        let keep = (-dt / lifetime).exp();
        self.grid.cells_mut().iter_mut().for_each(|v| *v *= keep);
    }

    /// Blends each cell with the mean of its 4 neighbours by `min(rate·dt, 1)`.
    ///
    /// Cells where `blocked` is true (walls) neither give nor receive pheromone.
    pub fn diffuse(&mut self, rate: f32, dt: f32, blocked: &Grid<bool>) {
        let k = (rate * dt).clamp(0.0, 1.0);
        if k == 0.0 {
            return;
        }
        let (w, h) = (self.grid.width(), self.grid.height());
        let cells = self.grid.cells();
        let walls = blocked.cells();
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                if walls[i] {
                    self.scratch[i] = 0.0;
                    continue;
                }
                let neighbours = [
                    (x > 0).then(|| i - 1),
                    (x + 1 < w).then(|| i + 1),
                    (y > 0).then(|| i - w),
                    (y + 1 < h).then(|| i + w),
                ];
                let (sum, count) = neighbours
                    .into_iter()
                    .flatten()
                    .filter(|&j| !walls[j])
                    .fold((0.0, 0u32), |(s, c), j| (s + cells[j], c + 1));
                self.scratch[i] = if count == 0 {
                    cells[i]
                } else {
                    cells[i] * (1.0 - k) + k * sum / count as f32
                };
            }
        }
        self.grid.cells_mut().copy_from_slice(&self.scratch);
    }

    /// Highest concentration (0 when empty).
    pub fn max(&self) -> f32 {
        self.grid.cells().iter().copied().fold(0.0, f32::max)
    }

    /// Sum of all concentrations.
    pub fn total(&self) -> f32 {
        self.grid.cells().iter().sum()
    }

    /// Clears the given cells.
    pub fn clear_cells(&mut self, cells: &[(usize, usize)]) {
        for &(x, y) in cells {
            *self.grid.get_mut(x, y) = 0.0;
        }
    }

    /// Removes every trace.
    pub fn clear(&mut self) {
        self.grid.fill(0.0);
    }
}
