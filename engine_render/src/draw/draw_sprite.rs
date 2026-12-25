use engine_common::color::Color;
use engine_common::vector::Vec2;

use crate::draw::draw_quad::{Quad, QuadDraw};
use crate::texture::TextureId;

/// A rectangle filled with a texture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sprite {
    pub texture: TextureId,
    /// Top left before rotation, logical pixels
    pub position: Vec2,
    /// Logical pixels
    pub size: Vec2,
    /// Clockwise around the center, radians
    pub rotation: f32,
    /// sRGB, multiplied with the texture
    pub color: Color,
    /// `None` for the whole texture
    pub region: Option<Region>,
    /// Corner radius, logical pixels
    pub radius: f32,
}

/// A rectangular region of a texture.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Region {
    /// Texture pixels
    pub position: Vec2,
    /// Texture pixels
    pub size: Vec2,
}

impl Sprite {
    /// White, no rotation, the whole texture.
    pub fn new(texture: TextureId, position: Vec2, size: Vec2) -> Self {
        Self {
            texture,
            position,
            size,
            rotation: 0.0,
            color: Color::WHITE,
            region: None,
            radius: 0.0,
        }
    }
}

impl QuadDraw for Sprite {
    fn quads(&self, out: &mut Vec<Quad>) {
        let mut quad = Quad {
            rotation: self.rotation,
            color: self.color.linear(),
            texture: Some(self.texture),
            radius: self.radius,
            ..Quad::new(self.position, self.size)
        };

        if let Some(region) = self.region {
            quad.uv_position = region.position / self.texture.size;
            quad.uv_size = region.size / self.texture.size;
        }

        out.push(quad);
    }
}
