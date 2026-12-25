use crate::draw::draw_quad::{Quad, QuadDraw};

/// Glyphs laid out by [`Font::text`](crate::font::Font::text).
#[derive(Debug, Clone, Default)]
pub struct Text {
    quads: Vec<Quad>,
}

impl Text {
    pub(crate) fn new(quads: Vec<Quad>) -> Self {
        Self { quads }
    }
}

impl QuadDraw for Text {
    fn quads(&self, out: &mut Vec<Quad>) {
        out.extend_from_slice(&self.quads);
    }
}
