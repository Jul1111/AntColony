//! A single ant building a tour node by node.

/// An ant walking through the graph during one iteration.
///
/// A tour over `n` nodes takes exactly `n` moves: `n − 1` to visit every node,
/// then one to return to the start.
#[derive(Debug, Clone, PartialEq)]
pub struct Ant {
    path: Vec<usize>,
    visited: Vec<bool>,
    returned: bool,
}

impl Ant {
    /// Places a new ant on `start` in a graph of `node_count` nodes.
    pub fn new(start: usize, node_count: usize) -> Self {
        let mut visited = vec![false; node_count];
        visited[start] = true;
        let mut path = Vec::with_capacity(node_count);
        path.push(start);
        Self {
            path,
            visited,
            returned: false,
        }
    }

    /// Node the ant started from.
    pub fn start(&self) -> usize {
        self.path[0]
    }

    /// Node the ant currently stands on.
    pub fn current(&self) -> usize {
        if self.returned {
            self.start()
        } else {
            self.path[self.path.len() - 1]
        }
    }

    /// Last edge crossed, if any.
    pub fn last_move(&self) -> Option<(usize, usize)> {
        if self.returned {
            Some((self.path[self.path.len() - 1], self.start()))
        } else if self.path.len() >= 2 {
            Some((
                self.path[self.path.len() - 2],
                self.path[self.path.len() - 1],
            ))
        } else {
            None
        }
    }

    /// Nodes visited so far, in order (excluding the return to start).
    pub fn path(&self) -> &[usize] {
        &self.path
    }

    /// Whether every node has been visited.
    pub fn has_visited_all(&self) -> bool {
        self.path.len() == self.visited.len()
    }

    /// Whether the ant has closed its tour.
    pub fn is_done(&self) -> bool {
        self.returned
    }

    /// Unvisited nodes.
    pub fn candidates(&self) -> Vec<usize> {
        self.visited
            .iter()
            .enumerate()
            .filter_map(|(j, &seen)| (!seen).then_some(j))
            .collect()
    }

    /// Moves to the unvisited node `next`.
    pub(crate) fn visit(&mut self, next: usize) {
        debug_assert!(!self.visited[next], "node {next} already visited");
        self.visited[next] = true;
        self.path.push(next);
    }

    /// Closes the tour by returning to the start node.
    pub(crate) fn return_home(&mut self) {
        debug_assert!(self.has_visited_all());
        self.returned = true;
    }

    /// Consumes the ant and returns its node order.
    pub(crate) fn into_path(self) -> Vec<usize> {
        self.path
    }
}
