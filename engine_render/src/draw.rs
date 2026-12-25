use std::collections::BTreeMap;

use engine_common::color::Color;

use crate::draw::draw_clip::Clip;
use crate::draw::draw_quad::{Quad, QuadDraw};

pub mod draw_circle;
pub mod draw_clip;
pub mod draw_line;
pub mod draw_quad;
pub mod draw_rect;
pub mod draw_sprite;
pub mod draw_text;

/// What to draw in one frame. [`clear`](Self::clear) and refill it every frame.
///
/// Lower `layer`s are drawn first, underneath.
#[derive(Debug, Clone)]
pub struct DrawList {
    /// sRGB
    pub background: Color,
    pub layer: i32,
    /// Applies to the items pushed while it is set
    pub clip: Option<Clip>,
    layers: BTreeMap<i32, Vec<Quad>>,
}

impl DrawList {
    pub fn new() -> Self {
        Self {
            background: Color::BLACK,
            layer: 0,
            clip: None,
            layers: BTreeMap::new(),
        }
    }

    /// Adds an item to the current `layer`, clipped by the current `clip`.
    pub fn push(&mut self, item: impl QuadDraw) {
        let quads = self.layers.entry(self.layer).or_default();
        let start = quads.len();

        item.quads(quads);

        for quad in &mut quads[start..] {
            quad.clip = self.clip;
        }
    }

    /// Removes all items and resets `layer` to 0 and `clip` to `None`. `background` stays.
    pub fn clear(&mut self) {
        self.layer = 0;
        self.clip = None;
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
