//! What the followed ant feels: the ant seen from above, always facing up, with the trail
//! that its antennae smell, the food in its crop and where it believes the nest is.

use bevy::math::Vec2;
use bevy_egui::egui::{self, Color32, Pos2, Shape, Stroke};
use egui_phosphor::regular as icons;
use forage_core::{Ant, AntState, Simulation};

/// Size of the icon of the nest, in pixels.
const HOUSE: f32 = 16.0;

/// What an ant feels, ready to be told or drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Senses {
    /// Trail at the left and right antennae, 0 (nothing) to 1 (very strong).
    pub smell: (f32, f32),
    /// How full its crop is, 0 to 1.
    pub crop: f32,
    /// Where it believes the nest is, seen from it: angle to its left in radians, and
    /// millimetres. `None` in the nest.
    pub nest: Option<(f32, f32)>,
    /// Angle to its left of the real nest.
    pub real_nest: f32,
    /// Millimetres between the real nest and where it believes it is.
    pub error: f32,
}

impl Senses {
    /// What `ant` feels now.
    pub fn of(ant: &Ant, sim: &Simulation) -> Self {
        let half = sim.params().pheromones.crowding.max(f32::EPSILON);
        let felt = |level: f32| level / (level + half);
        let (left, right) = sim.smell(ant);
        let nest = &sim.world().nest;
        let real = nest.position - ant.position;
        let left_of = |way: Vec2| Vec2::from_angle(ant.heading).angle_to(way);
        let away = ant.state != AntState::Resting && real.length() > nest.radius;
        Self {
            smell: (felt(left), felt(right)),
            crop: sim.crop(ant),
            nest: away.then(|| (left_of(ant.home), ant.home.length())),
            real_nest: left_of(real),
            error: ant.home.distance(real),
        }
    }

    /// The trail, in words. `faint` is the least that it notices, 0 to 1.
    pub fn trail(&self, faint: f32) -> &'static str {
        let (left, right) = self.smell;
        if left + right <= faint {
            "Nothing on either side"
        } else if left > 1.25 * right {
            "Stronger on its left"
        } else if right > 1.25 * left {
            "Stronger on its right"
        } else {
            "Same on both sides"
        }
    }
}

/// Colors of the drawing.
pub struct Colors {
    /// The ant.
    pub body: Color32,
    /// What it smells.
    pub trail: Color32,
    /// What it drank.
    pub food: Color32,
    /// The ring and the place of the real nest.
    pub faint: Color32,
}

/// Draws the ant in the middle of a new area of `size`; `stride` is the phase of its steps.
pub fn draw(ui: &mut egui::Ui, size: egui::Vec2, senses: &Senses, stride: f32, colors: &Colors) {
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let painter = ui.painter_at(rect);
    let ring = 0.5 * size.min_elem() - 12.0;
    // The body is drawn in units of a hundredth of the ring.
    let unit = ring / 100.0;
    let center = rect.center();
    let at = |x: f32, y: f32| center + unit * egui::vec2(x, -y);
    let line = |width: f32, color| Stroke::new(width * unit, color);

    painter.circle_stroke(center, ring, Stroke::new(1.0, colors.faint));

    // Smells, under the antennae: larger and denser with the trail.
    let tips = [(-1.0, senses.smell.0), (1.0, senses.smell.1)];
    for (side, level) in tips {
        let tip = at(side * 34.0, 74.0);
        // Faint trails, which already lead ants, stay visible.
        let shown = level.powf(0.4);
        painter.circle_stroke(tip, 17.0 * unit, Stroke::new(1.0, colors.faint));
        for (radius, opacity) in [(30.0, 0.25), (22.0, 0.45), (13.0, 1.0)] {
            let color = colors.trail.gamma_multiply(opacity * shown);
            painter.circle_filled(tip, radius * unit * (0.5 + 0.5 * shown), color);
        }
    }

    // Legs: three on each side, two groups that swing in turn.
    for (row, (from, knee, foot)) in [(14.0, 34.0, 42.0), (4.0, 6.0, -2.0), (-6.0, -22.0, -52.0)]
        .into_iter()
        .enumerate()
    {
        for side in [-1.0, 1.0] {
            let group = if (row % 2 == 0) == (side > 0.0) {
                1.0
            } else {
                -1.0
            };
            let swing = 6.0 * group * stride.sin();
            let points = vec![
                at(side * 5.0, from),
                at(side * 30.0, knee + 0.5 * swing),
                at(side * 50.0, foot + swing),
            ];
            painter.add(Shape::line(points, line(3.5, colors.body)));
        }
    }
    // Antennae: elbowed, up to what they smell.
    for (side, _) in tips {
        let points = vec![
            at(side * 6.0, 42.0),
            at(side * 24.0, 54.0),
            at(side * 34.0, 74.0),
        ];
        painter.add(Shape::line(points, line(3.0, colors.body)));
    }
    let ellipse = |y: f32, across: f32, along: f32, color| {
        Shape::ellipse_filled(at(0.0, y), unit * egui::vec2(across, along), color)
    };
    painter.add(ellipse(36.0, 11.0, 12.0, colors.body));
    painter.add(ellipse(8.0, 8.0, 18.0, colors.body));
    painter.add(ellipse(-14.0, 4.5, 5.0, colors.body));
    // The abdomen holds the crop, which fills up as the ant drinks.
    painter.add(ellipse(-42.0, 19.0, 26.0, colors.body));
    if senses.crop > 0.0 {
        let full = senses.crop.sqrt();
        painter.add(ellipse(-42.0, 14.0 * full, 21.0 * full, colors.food));
    }

    // The nest, on the ring: where it is, and where the ant believes it is.
    if let Some((believed, _)) = senses.nest {
        let toward = |left: f32| egui::vec2(-left.sin(), -left.cos());
        painter.text(
            center + ring * toward(senses.real_nest),
            egui::Align2::CENTER_CENTER,
            icons::HOUSE_LINE,
            egui::FontId::proportional(HOUSE),
            colors.body.gamma_multiply(0.75),
        );
        painter.add(needle(center, ring - HOUSE, toward(believed), colors.body));
    }
}

/// A triangle `ring` away from `center`, that points outward in direction `way`.
fn needle(center: Pos2, ring: f32, way: egui::Vec2, color: Color32) -> Shape {
    let side = 5.0 * way.rot90();
    let base = center + (ring - 8.0) * way;
    let points = vec![center + (ring + 5.0) * way, base + side, base - side];
    Shape::convex_polygon(points, color, Stroke::NONE)
}
