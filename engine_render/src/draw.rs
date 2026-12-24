use engine_common::color::Color;

use crate::renderer::renderer_quad::{Quad, QuadDraw};

pub mod draw_circle;
pub mod draw_line;
pub mod draw_rect;
pub mod draw_sprite;

#[derive(Debug, Clone)]
pub struct DrawList {
    pub background: Color,
    pub(crate) quads: Vec<Quad>,
}

impl DrawList {
    pub fn new() -> Self {
        Self {
            background: Color::BLACK,
            quads: Vec::new(),
        }
    }

    pub fn push(&mut self, item: impl QuadDraw) {
        item.quads(&mut self.quads);
    }

    pub fn clear(&mut self) {
        self.quads.clear();
    }
}

impl Default for DrawList {
    fn default() -> Self {
        Self::new()
    }
}
