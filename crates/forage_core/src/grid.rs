//! Uniform grid laid over the world.

use glam::Vec2;

/// A `width × height` grid of square cells of side `cell_size`, covering the
/// world rectangle `[0, width·cell_size] × [0, height·cell_size]`.
#[derive(Debug, Clone, PartialEq)]
pub struct Grid<T> {
    width: usize,
    height: usize,
    cell_size: f32,
    cells: Vec<T>,
}

impl<T: Clone> Grid<T> {
    /// Creates a grid covering a `world_size` rectangle, every cell set to `value`.
    ///
    /// The cell count is rounded up so the whole world is covered.
    pub fn covering(world_size: Vec2, cell_size: f32, value: T) -> Self {
        let width = ((world_size.x / cell_size).ceil() as usize).max(1);
        let height = ((world_size.y / cell_size).ceil() as usize).max(1);
        Self {
            width,
            height,
            cell_size,
            cells: vec![value; width * height],
        }
    }

    /// Sets every cell to `value`.
    pub fn fill(&mut self, value: T) {
        self.cells.iter_mut().for_each(|c| *c = value.clone());
    }
}

impl<T> Grid<T> {
    /// Number of columns.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Number of rows.
    pub fn height(&self) -> usize {
        self.height
    }

    /// Side of a cell, in world units.
    pub fn cell_size(&self) -> f32 {
        self.cell_size
    }

    /// Cell containing `position`, if inside the grid.
    pub fn cell_at(&self, position: Vec2) -> Option<(usize, usize)> {
        let x = (position.x / self.cell_size).floor();
        let y = (position.y / self.cell_size).floor();
        let inside =
            x >= 0.0 && y >= 0.0 && (x as usize) < self.width && (y as usize) < self.height;
        inside.then_some((x as usize, y as usize))
    }

    /// World position of the centre of cell `(x, y)`.
    pub fn cell_center(&self, x: usize, y: usize) -> Vec2 {
        Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * self.cell_size
    }

    /// Value of cell `(x, y)`.
    pub fn get(&self, x: usize, y: usize) -> &T {
        &self.cells[y * self.width + x]
    }

    /// Mutable value of cell `(x, y)`.
    pub fn get_mut(&mut self, x: usize, y: usize) -> &mut T {
        &mut self.cells[y * self.width + x]
    }

    /// Value of the cell containing `position`, if inside the grid.
    pub fn at(&self, position: Vec2) -> Option<&T> {
        self.cell_at(position).map(|(x, y)| self.get(x, y))
    }

    /// Mutable value of the cell containing `position`, if inside the grid.
    pub fn at_mut(&mut self, position: Vec2) -> Option<&mut T> {
        self.cell_at(position).map(|(x, y)| self.get_mut(x, y))
    }

    /// All cells, row by row (row 0 first).
    pub fn cells(&self) -> &[T] {
        &self.cells
    }

    /// All cells, mutable, row by row.
    pub fn cells_mut(&mut self) -> &mut [T] {
        &mut self.cells
    }

    /// Cells whose centre lies within `radius` of `center`, plus the cell
    /// containing `center` (so a brush smaller than a cell still hits one).
    pub fn cells_in_disc(&self, center: Vec2, radius: f32) -> Vec<(usize, usize)> {
        let to_cell =
            |v: f32, max: usize| ((v / self.cell_size).floor().max(0.0) as usize).min(max - 1);
        let (x0, x1) = (
            to_cell(center.x - radius, self.width),
            to_cell(center.x + radius, self.width),
        );
        let (y0, y1) = (
            to_cell(center.y - radius, self.height),
            to_cell(center.y + radius, self.height),
        );
        let mut cells: Vec<_> = (y0..=y1)
            .flat_map(|y| (x0..=x1).map(move |x| (x, y)))
            .filter(|&(x, y)| self.cell_center(x, y).distance_squared(center) <= radius * radius)
            .collect();
        if let Some(cell) = self.cell_at(center) {
            if !cells.contains(&cell) {
                cells.push(cell);
            }
        }
        cells
    }
}

impl Grid<bool> {
    /// Nearest `false` cell to `(x, y)` (4-neighbour breadth-first search).
    pub fn nearest_free(&self, x: usize, y: usize) -> Option<(usize, usize)> {
        let mut seen = vec![false; self.cells.len()];
        let mut queue = std::collections::VecDeque::from([(x, y)]);
        seen[y * self.width + x] = true;
        while let Some((cx, cy)) = queue.pop_front() {
            if !self.get(cx, cy) {
                return Some((cx, cy));
            }
            let neighbours = [
                (cx > 0).then(|| (cx - 1, cy)),
                (cx + 1 < self.width).then(|| (cx + 1, cy)),
                (cy > 0).then(|| (cx, cy - 1)),
                (cy + 1 < self.height).then(|| (cx, cy + 1)),
            ];
            for (nx, ny) in neighbours.into_iter().flatten() {
                let i = ny * self.width + nx;
                if !seen[i] {
                    seen[i] = true;
                    queue.push_back((nx, ny));
                }
            }
        }
        None
    }
}
