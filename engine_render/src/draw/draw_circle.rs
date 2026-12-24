use engine_common::color::Color;
use engine_common::vector::Vec2;

use crate::renderer::renderer_quad::{Quad, QuadDraw, QuadShape};

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Circle {
    pub center: Vec2,
    pub radius: f32,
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
