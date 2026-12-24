use engine_common::color::Color;
use engine_common::vector::Vec2;

use crate::renderer::renderer_quad::{Quad, QuadDraw};

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rect {
    pub position: Vec2,
    pub size: Vec2,
    pub rotation: f32,
    pub color: Color,
}

impl QuadDraw for Rect {
    fn quads(&self, out: &mut Vec<Quad>) {
        out.push(Quad {
            rotation: self.rotation,
            color: self.color.linear(),
            ..Quad::new(self.position, self.size)
        });
    }
}
