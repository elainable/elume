use engine_common::color::Color;
use engine_common::vector::Vec2;

use crate::draw::draw_quad::{Quad, QuadDraw};

/// A colored rectangle.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rect {
    /// Top left before rotation, logical pixels
    pub position: Vec2,
    /// Logical pixels
    pub size: Vec2,
    /// Clockwise around the center, radians
    pub rotation: f32,
    /// sRGB
    pub color: Color,
    /// Corner radius, logical pixels
    pub radius: f32,
    /// Outline width, logical pixels; 0 fills it
    pub stroke: f32,
}

impl QuadDraw for Rect {
    fn quads(&self, out: &mut Vec<Quad>) {
        out.push(Quad {
            rotation: self.rotation,
            color: self.color.linear(),
            radius: self.radius,
            stroke: self.stroke,
            ..Quad::new(self.position, self.size)
        });
    }
}
