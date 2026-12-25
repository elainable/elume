use std::collections::BTreeMap;

use engine_common::color::Color;

use crate::draw::draw_quad::{Quad, QuadDraw};

pub mod draw_circle;
pub mod draw_line;
pub mod draw_quad;
pub mod draw_rect;
pub mod draw_sprite;

/// What to draw in one frame. [`clear`](Self::clear) and refill it every frame.
///
/// Lower `layer`s are drawn first, underneath.
#[derive(Debug, Clone)]
pub struct DrawList {
    /// sRGB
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

    /// Adds an item to the current `layer`.
    pub fn push(&mut self, item: impl QuadDraw) {
        item.quads(self.layers.entry(self.layer).or_default());
    }

    /// Removes all items and resets `layer` to 0. `background` stays.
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
