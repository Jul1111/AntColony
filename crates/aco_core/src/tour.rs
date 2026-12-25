//! Closed tours built by ants.

use crate::instance::{Instance, Point};

/// A closed Hamiltonian tour: `path` visits every node once and returns to `path[0]`.
#[derive(Debug, Clone, PartialEq)]
pub struct Tour {
    path: Vec<usize>,
    length: f64,
}

impl Tour {
    /// Builds a tour from a node order and computes its closed length.
    pub fn new(path: Vec<usize>, instance: &Instance) -> Self {
        let length = closed_edges(&path)
            .map(|(a, b)| instance.distance(a, b))
            .sum();
        Self { path, length }
    }

    /// Node order (the closing edge back to the start is implicit).
    pub fn path(&self) -> &[usize] {
        &self.path
    }

    /// Total closed length.
    pub fn length(&self) -> f64 {
        self.length
    }

    /// Iterates over every edge of the closed tour.
    pub fn edges(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        closed_edges(&self.path)
    }

    /// Position reached after travelling `progress` (in `[0, 1]`) of the tour length.
    pub fn position_at(&self, instance: &Instance, progress: f64) -> Point {
        let nodes = instance.nodes();
        let mut remaining = progress.clamp(0.0, 1.0) * self.length;
        for (a, b) in self.edges() {
            let d = instance.distance(a, b);
            if remaining <= d && d > 0.0 {
                return nodes[a].lerp(nodes[b], remaining / d);
            }
            remaining -= d;
        }
        nodes[self.path[0]]
    }
}

fn closed_edges(path: &[usize]) -> impl Iterator<Item = (usize, usize)> + '_ {
    let n = path.len();
    (0..n).map(move |k| (path[k], path[(k + 1) % n]))
}
