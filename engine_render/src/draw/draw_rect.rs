use engine_common::color::Color;
use engine_common::vector::Vec2;

use crate::renderer::renderer_quad::{Quad, QuadDraw};

/// 색 사각형.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rect {
    /// 회전 전 왼쪽 위, 논리 픽셀
    pub position: Vec2,
    /// 논리 픽셀
    pub size: Vec2,
    /// 가운데를 축으로 시계 방향, 라디안
    pub rotation: f32,
    /// sRGB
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
