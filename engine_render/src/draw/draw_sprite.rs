use engine_common::color::Color;
use engine_common::vector::Vec2;

use crate::renderer::renderer_quad::{Quad, QuadDraw};
use crate::texture::TextureId;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sprite {
    pub texture: TextureId,
    pub position: Vec2,
    pub size: Vec2,
    pub rotation: f32,
    pub color: Color,
    pub region: Option<Region>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Region {
    pub position: Vec2,
    pub size: Vec2,
}

impl Sprite {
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
