//! Symmetric pheromone matrix.

/// Pheromone levels on every edge of a complete, undirected graph.
#[derive(Debug, Clone, PartialEq)]
pub struct PheromoneMatrix {
    size: usize,
    values: Vec<f64>,
}

impl PheromoneMatrix {
    /// Creates a `size` × `size` matrix filled with `initial`.
    pub fn new(size: usize, initial: f64) -> Self {
        Self {
            size,
            values: vec![initial; size * size],
        }
    }

    /// Number of nodes.
    pub fn size(&self) -> usize {
        self.size
    }

    /// Pheromone on edge `(i, j)`.
    pub fn get(&self, i: usize, j: usize) -> f64 {
        self.values[i * self.size + j]
    }

    /// Sets edge `(i, j)` (both directions) to `value`.
    pub fn set(&mut self, i: usize, j: usize, value: f64) {
        self.values[i * self.size + j] = value;
        self.values[j * self.size + i] = value;
    }

    /// Adds `amount` to edge `(i, j)` (both directions).
    pub fn deposit(&mut self, i: usize, j: usize, amount: f64) {
        self.values[i * self.size + j] += amount;
        self.values[j * self.size + i] += amount;
    }

    /// Multiplies every edge by `1 - rate`.
    pub fn evaporate(&mut self, rate: f64) {
        let keep = 1.0 - rate;
        self.values.iter_mut().for_each(|v| *v *= keep);
    }

    /// Clamps every edge to `[min, max]`.
    pub fn clamp(&mut self, min: f64, max: f64) {
        self.values.iter_mut().for_each(|v| *v = v.clamp(min, max));
    }

    /// Resets every edge to `value`.
    pub fn fill(&mut self, value: f64) {
        self.values.iter_mut().for_each(|v| *v = value);
    }

    /// Highest pheromone level over off-diagonal edges.
    pub fn max(&self) -> f64 {
        self.edges().map(|(_, _, v)| v).fold(0.0, f64::max)
    }

    /// Iterates over every undirected edge `(i, j, level)` with `i < j`.
    pub fn edges(&self) -> impl Iterator<Item = (usize, usize, f64)> + '_ {
        let n = self.size;
        (0..n).flat_map(move |i| ((i + 1)..n).map(move |j| (i, j, self.get(i, j))))
    }
}
