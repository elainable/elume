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

/// 창 하나에 [`DrawList`]를 그린다.
pub struct Renderer {
    window: Arc<Window>,
    gpu: Gpu,
    textures: TextureStore,
    quad: QuadPipeline,
}

impl Renderer {
    /// 창에 GPU를 연결한다. 어댑터나 장치를 얻지 못하면 실패한다.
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

    /// 끄면 화면 주사율을 기다리지 않아 입력 지연이 줄지만, 화면이 찢어지고 전력을 더 쓴다.
    pub fn set_vsync(&mut self, vsync: bool) {
        self.gpu.set_vsync(vsync);
    }

    /// 창 크기가 바뀌면 물리 픽셀 크기로 불러 준다.
    pub fn resize(&mut self, width: u32, height: u32) {
        self.gpu.resize(width, height);
    }

    /// sRGB RGBA 픽셀로 텍스처를 만든다. 왼쪽 위부터 줄 단위, 한 픽셀에 4바이트.
    ///
    /// 크기가 0이거나 `rgba` 길이가 `width * height * 4`가 아니면 `None`.
    pub fn texture(
        &mut self,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Option<TextureId> {
        self.textures.create(&self.gpu, width, height, rgba)
    }

    /// `background`로 지우고 낮은 `layer`부터, 같은 `layer`는 넣은 순서대로 그려 화면에 낸다.
    ///
    /// 창이 가려졌거나 surface를 다시 만드는 중이면 그리지 않고 `Ok`.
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
