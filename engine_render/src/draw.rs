use std::collections::BTreeMap;

use engine_common::color::Color;

use crate::draw::draw_clip::Clip;
use crate::draw::draw_gradient::Gradient;
use crate::draw::draw_quad::{Quad, QuadDraw};
use crate::draw::draw_transform::Transform;

pub mod draw_circle;
pub mod draw_clip;
pub mod draw_gradient;
pub mod draw_line;
pub mod draw_quad;
pub mod draw_rect;
pub mod draw_sprite;
pub mod draw_text;
pub mod draw_transform;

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
    /// Applies to the items pushed while it is set
    pub gradient: Option<Gradient>,
    /// Applies to the items pushed while it is set
    pub transform: Transform,
    layers: BTreeMap<i32, Vec<Quad>>,
}

impl DrawList {
    pub fn new() -> Self {
        Self {
            background: Color::BLACK,
            layer: 0,
            clip: None,
            gradient: None,
            transform: Transform::IDENTITY,
            layers: BTreeMap::new(),
        }
    }

    /// Adds an item to the current `layer`, moved by the current `transform`
    /// and clipped by the current `clip`. The clip is not transformed.
    pub fn push(&mut self, item: impl QuadDraw) {
        let quads = self.layers.entry(self.layer).or_default();
        let start = quads.len();

        item.quads(quads);

        for quad in &mut quads[start..] {
            if self.transform != Transform::IDENTITY {
                self.transform.apply(quad);
            }

            quad.clip = self.clip;
            quad.gradient = self.gradient;
        }
    }

    /// Removes all items and resets `layer`, `clip`, `gradient` and
    /// `transform`. `background` stays.
    pub fn clear(&mut self) {
        self.layer = 0;
        self.clip = None;
        self.gradient = None;
        self.transform = Transform::IDENTITY;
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
