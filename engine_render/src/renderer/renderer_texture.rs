use wgpu::{BindGroup, BindGroupLayout, BindingResource, Sampler};

use engine_common::vector::Vec2;

use crate::gpu::Gpu;
use crate::texture::TextureId;

pub struct TextureStore {
    layout: BindGroupLayout,
    sampler: Sampler,
    white: BindGroup,
    textures: Vec<BindGroup>,
}

impl TextureStore {
    pub fn new(gpu: &Gpu, layout: BindGroupLayout) -> Self {
        let sampler = gpu.sampler();
        let white = bind(gpu, &layout, &sampler, 1, 1, &[255; 4]);

        Self {
            layout,
            sampler,
            white,
            textures: Vec::new(),
        }
    }

    pub fn create(
        &mut self,
        gpu: &Gpu,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Option<TextureId> {
        let pixels = width as usize * height as usize;

        if pixels == 0 || rgba.len() != pixels * 4 {
            return None;
        }

        let id = TextureId {
            index: self.textures.len() as u32,
            size: Vec2::new(width as f32, height as f32),
        };

        self.textures.push(bind(
            gpu,
            &self.layout,
            &self.sampler,
            width,
            height,
            rgba,
        ));

        Some(id)
    }

    pub fn bind_group(&self, id: Option<TextureId>) -> &BindGroup {
        id.and_then(|id| self.textures.get(id.index as usize))
            .unwrap_or(&self.white)
    }
}

fn bind(
    gpu: &Gpu,
    layout: &BindGroupLayout,
    sampler: &Sampler,
    width: u32,
    height: u32,
    rgba: &[u8],
) -> BindGroup {
    let view = gpu.texture(width, height, rgba);

    gpu.bind_group(
        layout,
        &[
            BindingResource::TextureView(&view),
            BindingResource::Sampler(sampler),
        ],
    )
}
