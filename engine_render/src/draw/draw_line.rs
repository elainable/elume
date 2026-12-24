use engine_common::color::Color;
use engine_common::vector::Vec2;

use crate::renderer::renderer_quad::{Quad, QuadDraw};

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Line {
    pub start: Vec2,
    pub end: Vec2,
    pub thickness: f32,
    pub color: Color,
}

impl QuadDraw for Line {
    fn quads(&self, out: &mut Vec<Quad>) {
        let direction = self.end - self.start;
        let center = (self.start + self.end) * 0.5;
        let size = Vec2::new(direction.length(), self.thickness);

        out.push(Quad {
            rotation: direction.angle(),
            color: self.color.linear(),
            ..Quad::new(center - size * 0.5, size)
        });
    }
}
