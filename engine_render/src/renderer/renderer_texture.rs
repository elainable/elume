use wgpu::{
    BindGroup, BindGroupLayout, BindingResource, FilterMode, Sampler, Texture,
};

use engine_common::vector::Vec2;

use crate::gpu::Gpu;
use crate::texture::TextureId;

pub struct TextureStore {
    layout: BindGroupLayout,
    nearest: Sampler,
    linear: Sampler,
    white: (Texture, BindGroup),
    textures: Vec<(Texture, BindGroup)>,
}

impl TextureStore {
    pub fn new(gpu: &Gpu, layout: BindGroupLayout) -> Self {
        let nearest = gpu.sampler(FilterMode::Nearest);
        let linear = gpu.sampler(FilterMode::Linear);
        let white = bind(gpu, &layout, &nearest, 1, 1, &[255; 4]);

        Self {
            layout,
            nearest,
            linear,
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
        filter: FilterMode,
    ) -> Option<TextureId> {
        let pixels = width as usize * height as usize;

        if pixels == 0 || rgba.len() != pixels * 4 {
            return None;
        }

        let id = TextureId {
            index: self.textures.len() as u32,
            size: Vec2::new(width as f32, height as f32),
        };

        let sampler = match filter {
            FilterMode::Nearest => &self.nearest,
            FilterMode::Linear => &self.linear,
        };

        self.textures.push(bind(
            gpu,
            &self.layout,
            sampler,
            width,
            height,
            rgba,
        ));

        Some(id)
    }

    pub fn write(&self, gpu: &Gpu, id: TextureId, rgba: &[u8]) {
        if let Some((texture, _)) = self.textures.get(id.index as usize) {
            gpu.write_texture(texture, rgba);
        }
    }

    pub fn bind_group(&self, id: Option<TextureId>) -> &BindGroup {
        let (_, bind_group) = id
            .and_then(|id| self.textures.get(id.index as usize))
            .unwrap_or(&self.white);

        bind_group
    }
}

fn bind(
    gpu: &Gpu,
    layout: &BindGroupLayout,
    sampler: &Sampler,
    width: u32,
    height: u32,
    rgba: &[u8],
) -> (Texture, BindGroup) {
    let texture = gpu.texture(width, height, rgba);
    let view = texture.create_view(&Default::default());
    let bind_group = gpu.bind_group(
        layout,
        &[
            BindingResource::TextureView(&view),
            BindingResource::Sampler(sampler),
        ],
    );

    (texture, bind_group)
}
