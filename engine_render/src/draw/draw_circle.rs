use engine_common::color::Color;
use engine_common::vector::Vec2;

use crate::draw::draw_quad::{Quad, QuadDraw, QuadShape};

/// A circle with a one pixel soft edge.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Circle {
    /// Logical pixels
    pub center: Vec2,
    /// Logical pixels
    pub radius: f32,
    /// sRGB
    pub color: Color,
}

impl QuadDraw for Circle {
    fn quads(&self, out: &mut Vec<Quad>) {
        let radius = Vec2::new(self.radius, self.radius);

        out.push(Quad {
            color: self.color.linear(),
            shape: QuadShape::Ellipse,
            ..Quad::new(self.center - radius, radius * 2.0)
        });
    }
}
