use engine_common::vector::Vec2;

use crate::draw::draw_clip::Clip;
use crate::draw::draw_gradient::Gradient;
use crate::texture::TextureId;

/// The basic drawing unit: one rectangle on screen and how to fill it.
#[derive(Debug, Clone, Copy)]
pub struct Quad {
    /// Top left before rotation, logical pixels
    pub position: Vec2,
    /// Logical pixels
    pub size: Vec2,
    /// Clockwise around the center, radians
    pub rotation: f32,
    /// Linear RGBA
    pub color: [f32; 4],
    pub texture: Option<TextureId>,
    /// Fraction of the texture, 0..1
    pub uv_position: Vec2,
    /// Fraction of the texture, 0..1
    pub uv_size: Vec2,
    pub shape: QuadShape,
    /// Corner radius of a `Rect` shape, logical pixels
    pub radius: f32,
    /// Outline width of a `Rect` shape, logical pixels; 0 fills it
    pub stroke: f32,
    pub clip: Option<Clip>,
    pub gradient: Option<Gradient>,
}

/// The shape that fills a quad.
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
            radius: 0.0,
            stroke: 0.0,
            clip: None,
            gradient: None,
        }
    }
}

/// Anything [`DrawList::push`](crate::draw::DrawList::push) accepts. Turns itself into quads pushed to `out`.
pub trait QuadDraw {
    fn quads(&self, out: &mut Vec<Quad>);
}
