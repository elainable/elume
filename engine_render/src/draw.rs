use std::collections::BTreeMap;

use engine_common::color::Color;

use crate::draw::draw_quad::{Quad, QuadDraw};

pub mod draw_circle;
pub mod draw_line;
pub mod draw_quad;
pub mod draw_rect;
pub mod draw_sprite;

/// 한 프레임에 그릴 것들. 매 프레임 [`clear`](Self::clear)하고 다시 채운다.
///
/// 낮은 `layer`가 먼저, 아래에 그려진다.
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

    /// 지금 `layer`에 그릴 것을 넣는다.
    pub fn push(&mut self, item: impl QuadDraw) {
        item.quads(self.layers.entry(self.layer).or_default());
    }

    /// 그릴 것을 비우고 `layer`를 0으로 되돌린다. `background`는 그대로.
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
