use engine_common::vector::Vec2;

use crate::texture::TextureId;

pub mod quad_batch;
pub mod quad_buffer;
pub mod quad_instance;
pub mod quad_pipeline;

#[derive(Debug, Clone, Copy)]
pub struct Quad {
    pub position: Vec2,
    pub size: Vec2,
    pub rotation: f32,
    pub color: [f32; 4],
    pub texture: Option<TextureId>,
    pub uv_position: Vec2,
    pub uv_size: Vec2,
    pub shape: QuadShape,
}

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuadShape {
    Rect = 0,
    Ellipse = 1,
}

impl Quad {
    pub fn new(position: Vec2, size: Vec2) -> Self {
        Self {
            position,
            size,
            rotation: 0.0,
            color: [1.0; 4],
            texture: None,
            uv_position: Vec2::new(0.0, 0.0),
            uv_size: Vec2::new(1.0, 1.0),
            shape: QuadShape::Rect,
        }
    }
}

pub trait QuadDraw {
    fn quads(&self, out: &mut Vec<Quad>);
}
