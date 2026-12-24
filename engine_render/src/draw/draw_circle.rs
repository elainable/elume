use engine_common::color::Color;
use engine_common::vector::Vec2;

use crate::renderer::renderer_quad::{Quad, QuadDraw, QuadShape};

/// 원. 가장자리는 한 픽셀만큼 부드럽다.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Circle {
    /// 논리 픽셀
    pub center: Vec2,
    /// 논리 픽셀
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
