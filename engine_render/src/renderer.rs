use std::sync::Arc;

use winit::window::Window;

use engine_common::vector::Vec2;

use crate::draw::DrawList;
use crate::gpu::Gpu;
use crate::gpu::gpu_error::GpuError;
use crate::gpu::gpu_frame::Frame;
use crate::renderer::renderer_quad::quad_pipeline::QuadPipeline;
use crate::renderer::renderer_texture::TextureStore;
use crate::texture::TextureId;

pub mod renderer_quad;
pub mod renderer_texture;

pub struct Renderer {
    window: Arc<Window>,
    gpu: Gpu,
    textures: TextureStore,
    quad: QuadPipeline,
}

impl Renderer {
    pub async fn new(window: Arc<Window>) -> Result<Self, GpuError> {
        let gpu = Gpu::new(window.clone()).await?;
        let quad = QuadPipeline::new(&gpu);
        let textures = TextureStore::new(&gpu, quad.texture_layout());

        Ok(Self {
            window,
            gpu,
            textures,
            quad,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.gpu.resize(width, height);
    }

    pub fn texture(
        &mut self,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Option<TextureId> {
        self.textures.create(&self.gpu, width, height, rgba)
    }

    pub fn render(&mut self, list: &DrawList) -> Result<(), GpuError> {
        let Some(frame) = self.frame()? else {
            return Ok(());
        };

        self.quad
            .upload(&self.gpu, self.screen_size(), &list.quads());

        self.gpu.render_pass(frame, list.background, |pass| {
            self.quad.draw(pass, &self.textures);
        });

        Ok(())
    }

    fn frame(&mut self) -> Result<Option<Frame>, GpuError> {
        match self.gpu.frame() {
            Err(GpuError::SurfaceLost) => {
                self.gpu.recreate_surface(self.window.clone())?;
                Ok(None)
            }
            result => result,
        }
    }

    fn screen_size(&self) -> Vec2 {
        let scale = self.window.scale_factor() as f32;
        let config = &self.gpu.surface_config;

        Vec2::new(config.width as f32 / scale, config.height as f32 / scale)
    }
}
