use std::sync::Arc;

use winit::window::Window;

use engine_common::vector::Vec2;

use crate::draw::DrawList;
use crate::gpu::Gpu;
use crate::gpu::gpu_error::GpuError;
use crate::gpu::gpu_frame::Frame;
use crate::renderer::renderer_quad::QuadPipeline;
use crate::renderer::renderer_texture::TextureStore;
use crate::texture::TextureId;

pub(crate) mod renderer_quad;
pub(crate) mod renderer_texture;

/// Draws a [`DrawList`] to one window.
pub struct Renderer {
    window: Arc<Window>,
    gpu: Gpu,
    textures: TextureStore,
    quad: QuadPipeline,
}

impl Renderer {
    /// Connects the GPU to the window. Fails without a usable adapter or device.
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

    /// Off skips waiting for the display refresh: lower input latency, but tearing and more power.
    pub fn set_vsync(&mut self, vsync: bool) {
        self.gpu.set_vsync(vsync);
    }

    /// Call when the window is resized, with the size in physical pixels.
    pub fn resize(&mut self, width: u32, height: u32) {
        self.gpu.resize(width, height);
    }

    /// Creates a texture from sRGB RGBA pixels, rows from the top left, 4 bytes per pixel.
    ///
    /// `None` if the size is zero or `rgba` is not `width * height * 4` bytes long.
    pub fn texture(
        &mut self,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Option<TextureId> {
        self.textures.create(&self.gpu, width, height, rgba)
    }

    /// Clears to `background`, draws from the lowest `layer` (push order within a `layer`) and presents.
    ///
    /// Draws nothing and returns `Ok` while the window is hidden or the surface is being recreated.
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
