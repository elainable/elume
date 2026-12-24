use engine_common::color::Color;
use engine_common::vector::Vec2;

use crate::renderer::renderer_quad::{Quad, QuadDraw};
use crate::texture::TextureId;

/// 텍스처를 그린 사각형.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sprite {
    pub texture: TextureId,
    /// 회전 전 왼쪽 위, 논리 픽셀
    pub position: Vec2,
    /// 논리 픽셀
    pub size: Vec2,
    /// 가운데를 축으로 시계 방향, 라디안
    pub rotation: f32,
    /// sRGB, 텍스처 색에 곱한다
    pub color: Color,
    /// `None`이면 텍스처 전체
    pub region: Option<Region>,
}

/// 텍스처 안의 사각형 영역.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Region {
    /// 텍스처 픽셀
    pub position: Vec2,
    /// 텍스처 픽셀
    pub size: Vec2,
}

impl Sprite {
    /// 흰색, 회전 없음, 텍스처 전체로 만든다.
    pub fn new(texture: TextureId, position: Vec2, size: Vec2) -> Self {
        Self {
            texture,
            position,
            size,
            rotation: 0.0,
            color: Color::WHITE,
            region: None,
        }
    }
}

impl QuadDraw for Sprite {
    fn quads(&self, out: &mut Vec<Quad>) {
        let mut quad = Quad {
            rotation: self.rotation,
            color: self.color.linear(),
            texture: Some(self.texture),
            ..Quad::new(self.position, self.size)
        };

        if let Some(region) = self.region {
            quad.uv_position = region.position / self.texture.size;
            quad.uv_size = region.size / self.texture.size;
        }

        out.push(quad);
    }
}
