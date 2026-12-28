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
    clip_rotation: f32,
    color_end: [f32; 4],
    gradient: [f32; 3],
}

impl QuadInstance {
    const ATTRIBUTES: [VertexAttribute; 13] = wgpu::vertex_attr_array![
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
        10 => Float32,
        11 => Float32x4,
        12 => Float32x3,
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
            clip_rotation: quad.clip.map_or(0.0, |clip| clip.rotation),
            color_end: quad
                .gradient
                .map_or(quad.color, |gradient| gradient.color.linear()),
            gradient: quad.gradient.map_or([0.0; 3], |gradient| {
                [gradient.rotation, gradient.offset.x, gradient.offset.y]
            }),
        }
    }
}

const UNCLIPPED: [f32; 4] = [0.0, 0.0, f32::MAX, f32::MAX];

fn bounds(clip: Clip) -> [f32; 4] {
    let half = clip.size * 0.5;
    let center = clip.position + half;

    [center.x, center.y, half.x, half.y]
}
