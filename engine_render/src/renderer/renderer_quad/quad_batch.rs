use std::ops::Range;

use crate::renderer::renderer_quad::Quad;
use crate::texture::TextureId;

pub struct QuadBatch {
    pub texture: Option<TextureId>,
    pub range: Range<u32>,
}

impl QuadBatch {
    pub fn group(quads: &[Quad]) -> Vec<Self> {
        let mut batches: Vec<Self> = Vec::new();

        for (index, quad) in (0..).zip(quads) {
            match batches.last_mut() {
                Some(batch) if batch.texture == quad.texture => {
                    batch.range.end = index + 1;
                }
                _ => batches.push(Self {
                    texture: quad.texture,
                    range: index..index + 1,
                }),
            }
        }

        batches
    }
}
