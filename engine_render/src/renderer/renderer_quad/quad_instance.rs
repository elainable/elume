use std::mem::size_of;

use bytemuck::{Pod, Zeroable};
use wgpu::{VertexAttribute, VertexBufferLayout, VertexStepMode};

use crate::draw::draw_clip::Clip;
use crate::draw::draw_quad::Quad;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct QuadInstance {
    position: [f32; 2],
    size: [f32; 2],
    uv_position: [f32; 2],
    uv_size: [f32; 2],
    color: [f32; 4],
    rotation: f32,
    shape: u32,
    radius: f32,
    stroke: f32,
    clip: [f32; 4],
}

impl QuadInstance {
    const ATTRIBUTES: [VertexAttribute; 10] = wgpu::vertex_attr_array![
        0 => Float32x2,
        1 => Float32x2,
        2 => Float32x2,
        3 => Float32x2,
        4 => Float32x4,
        5 => Float32,
        6 => Uint32,
        7 => Float32,
        8 => Float32,
        9 => Float32x4,
    ];

    pub fn layout() -> VertexBufferLayout<'static> {
        VertexBufferLayout {
            array_stride: size_of::<Self>() as u64,
            step_mode: VertexStepMode::Instance,
            attributes: &Self::ATTRIBUTES,
        }
    }
}

impl From<&Quad> for QuadInstance {
    fn from(quad: &Quad) -> Self {
        Self {
            position: quad.position.into(),
            size: quad.size.into(),
            uv_position: quad.uv_position.into(),
            uv_size: quad.uv_size.into(),
            color: quad.color,
            rotation: quad.rotation,
            shape: quad.shape as u32,
            radius: quad.radius,
            stroke: quad.stroke,
            clip: quad.clip.map_or(UNCLIPPED, bounds),
        }
    }
}

const UNCLIPPED: [f32; 4] = [f32::MIN, f32::MIN, f32::MAX, f32::MAX];

fn bounds(clip: Clip) -> [f32; 4] {
    let end = clip.position + clip.size;

    [clip.position.x, clip.position.y, end.x, end.y]
}
