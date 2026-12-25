//! Problem instances (symmetric Euclidean TSP) and their generators.

use rand::RngExt;
use serde::{Deserialize, Serialize};

use crate::error::{AcoError, AcoResult};
use crate::params::{non_negative, positive};
use crate::SimRng;

/// A point in world space. Units are abstract; the renderer fits them to the screen.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point {
    /// Horizontal coordinate.
    pub x: f64,
    /// Vertical coordinate.
    pub y: f64,
}

impl Point {
    /// Creates a point.
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Euclidean distance to `other`.
    pub fn distance(self, other: Self) -> f64 {
        (self.x - other.x).hypot(self.y - other.y)
    }

    /// Linear interpolation between `self` and `other` (`t` in `[0, 1]`).
    pub fn lerp(self, other: Self, t: f64) -> Self {
        Self::new(
            self.x + (other.x - self.x) * t,
            self.y + (other.y - self.y) * t,
        )
    }
}

/// Axis-aligned bounding box of an instance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    /// Lower-left corner.
    pub min: Point,
    /// Upper-right corner.
    pub max: Point,
}

impl Bounds {
    /// Width of the box.
    pub fn width(&self) -> f64 {
        self.max.x - self.min.x
    }

    /// Height of the box.
    pub fn height(&self) -> f64 {
        self.max.y - self.min.y
    }

    /// Centre of the box.
    pub fn center(&self) -> Point {
        self.min.lerp(self.max, 0.5)
    }
}

/// A symmetric Euclidean TSP instance with a precomputed distance matrix.
#[derive(Debug, Clone)]
pub struct Instance {
    nodes: Vec<Point>,
    distances: Vec<f64>,
}

impl Instance {
    /// Builds an instance from its nodes. Requires at least two nodes.
    pub fn new(nodes: Vec<Point>) -> AcoResult<Self> {
        if nodes.len() < 2 {
            return Err(AcoError::InvalidInstance(format!(
                "at least 2 nodes are required, got {}",
                nodes.len()
            )));
        }
        let n = nodes.len();
        let mut distances = vec![0.0; n * n];
        for i in 0..n {
            for j in (i + 1)..n {
                let d = nodes[i].distance(nodes[j]);
                distances[i * n + j] = d;
                distances[j * n + i] = d;
            }
        }
        Ok(Self { nodes, distances })
    }

    /// Number of nodes.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Always false: an instance holds at least two nodes.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// The nodes.
    pub fn nodes(&self) -> &[Point] {
        &self.nodes
    }

    /// Distance between nodes `i` and `j`.
    pub fn distance(&self, i: usize, j: usize) -> f64 {
        self.distances[i * self.len() + j]
    }

    /// Bounding box of all nodes.
    pub fn bounds(&self) -> Bounds {
        let first = self.nodes[0];
        self.nodes.iter().fold(
            Bounds {
                min: first,
                max: first,
            },
            |b, p| Bounds {
                min: Point::new(b.min.x.min(p.x), b.min.y.min(p.y)),
                max: Point::new(b.max.x.max(p.x), b.max.y.max(p.y)),
            },
        )
    }
}

/// Something able to produce an [`Instance`].
///
/// Implement this trait to add a new way of laying out nodes.
pub trait InstanceGenerator {
    /// Generates a new instance.
    fn generate(&self, rng: &mut SimRng) -> AcoResult<Instance>;
}

/// Declarative description of an instance generator, loaded from configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum InstanceConfig {
    /// Nodes drawn uniformly in a `width` × `height` rectangle.
    Uniform {
        /// Number of nodes.
        count: usize,
        /// Rectangle width.
        width: f64,
        /// Rectangle height.
        height: f64,
    },
    /// Nodes evenly spaced on a circle (optimal tour is the circle itself).
    Circle {
        /// Number of nodes.
        count: usize,
        /// Circle radius.
        radius: f64,
    },
    /// Gaussian-ish clusters scattered in a rectangle.
    Clusters {
        /// Number of clusters.
        clusters: usize,
        /// Nodes per cluster.
        per_cluster: usize,
        /// Maximum distance of a node from its cluster centre.
        spread: f64,
        /// Rectangle width.
        width: f64,
        /// Rectangle height.
        height: f64,
    },
}

/// Identifies a layout without its parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayoutKind {
    /// Uniform random rectangle.
    Uniform,
    /// Evenly spaced on a circle.
    Circle,
    /// Clusters scattered in a rectangle.
    Clusters,
}

impl LayoutKind {
    /// Every known layout, in display order.
    pub const ALL: [Self; 3] = [Self::Uniform, Self::Circle, Self::Clusters];

    /// Human readable name.
    pub fn label(self) -> &'static str {
        match self {
            Self::Uniform => "Uniform",
            Self::Circle => "Circle",
            Self::Clusters => "Clusters",
        }
    }
}

impl InstanceConfig {
    /// Which layout this configures.
    pub fn kind(&self) -> LayoutKind {
        match self {
            Self::Uniform { .. } => LayoutKind::Uniform,
            Self::Circle { .. } => LayoutKind::Circle,
            Self::Clusters { .. } => LayoutKind::Clusters,
        }
    }

    /// Number of nodes the generator produces.
    pub fn node_count(&self) -> usize {
        match self {
            Self::Uniform { count, .. } | Self::Circle { count, .. } => *count,
            Self::Clusters {
                clusters,
                per_cluster,
                ..
            } => clusters * per_cluster,
        }
    }

    /// Checks that the generator will produce a valid instance.
    pub fn validate(&self) -> AcoResult<()> {
        match self {
            Self::Uniform { width, height, .. } => {
                positive("instance.width", *width)?;
                positive("instance.height", *height)?;
            }
            Self::Circle { radius, .. } => positive("instance.radius", *radius)?,
            Self::Clusters {
                spread,
                width,
                height,
                ..
            } => {
                non_negative("instance.spread", *spread)?;
                positive("instance.width", *width)?;
                positive("instance.height", *height)?;
            }
        }
        let count = self.node_count();
        if count < 2 {
            return Err(AcoError::InvalidInstance(format!(
                "at least 2 nodes are required, got {count}"
            )));
        }
        Ok(())
    }
}

impl InstanceGenerator for InstanceConfig {
    fn generate(&self, rng: &mut SimRng) -> AcoResult<Instance> {
        let nodes = match self {
            Self::Uniform {
                count,
                width,
                height,
            } => (0..*count)
                .map(|_| Point::new(rng.random::<f64>() * width, rng.random::<f64>() * height))
                .collect(),
            Self::Circle { count, radius } => (0..*count)
                .map(|k| {
                    let angle = std::f64::consts::TAU * k as f64 / *count as f64;
                    Point::new(radius * angle.cos(), radius * angle.sin())
                })
                .collect(),
            Self::Clusters {
                clusters,
                per_cluster,
                spread,
                width,
                height,
            } => {
                let mut nodes = Vec::with_capacity(clusters * per_cluster);
                for _ in 0..*clusters {
                    let centre =
                        Point::new(rng.random::<f64>() * width, rng.random::<f64>() * height);
                    for _ in 0..*per_cluster {
                        let angle = rng.random::<f64>() * std::f64::consts::TAU;
                        // Average of two uniforms biases points toward the centre.
                        let r = spread * (rng.random::<f64>() + rng.random::<f64>()) / 2.0;
                        nodes.push(Point::new(
                            centre.x + r * angle.cos(),
                            centre.y + r * angle.sin(),
                        ));
                    }
                }
                nodes
            }
        };
        Instance::new(nodes)
    }
}
