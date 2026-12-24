use std::collections::BTreeMap;

use engine_common::color::Color;

use crate::renderer::renderer_quad::{Quad, QuadDraw};

pub mod draw_circle;
pub mod draw_line;
pub mod draw_rect;
pub mod draw_sprite;

#[derive(Debug, Clone)]
pub struct DrawList {
    pub background: Color,
    pub layer: i32,
    layers: BTreeMap<i32, Vec<Quad>>,
}

impl DrawList {
    pub fn new() -> Self {
        Self {
            background: Color::BLACK,
            layer: 0,
            layers: BTreeMap::new(),
        }
    }

    pub fn push(&mut self, item: impl QuadDraw) {
        item.quads(self.layers.entry(self.layer).or_default());
    }

    pub fn clear(&mut self) {
        self.layer = 0;
        self.layers.clear();
    }

    pub(crate) fn quads(&self) -> Vec<Quad> {
        self.layers.values().flatten().copied().collect()
    }
}

impl Default for DrawList {
    fn default() -> Self {
        Self::new()
    }
}
