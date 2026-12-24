use wgpu::{
    Color as ClearColor, CurrentSurfaceTexture, LoadOp, Operations, RenderPass,
    RenderPassColorAttachment, RenderPassDescriptor, StoreOp, SurfaceTexture,
    TextureView,
};

use engine_common::color::Color;

use crate::gpu::Gpu;
use crate::gpu::gpu_error::GpuError;

pub struct Frame {
    texture_view: TextureView,
    surface_texture: SurfaceTexture,
    reconfigure: bool,
}

impl Gpu {
    pub fn frame(&self) -> Result<Option<Frame>, GpuError> {
        if !self.has_size() {
            return Ok(None);
        }

        let (surface_texture, reconfigure) = match self
            .surface
            .get_current_texture()
        {
            CurrentSurfaceTexture::Success(texture) => (texture, false),
            CurrentSurfaceTexture::Suboptimal(texture) => (texture, true),
            CurrentSurfaceTexture::Timeout
            | CurrentSurfaceTexture::Occluded => {
                return Ok(None);
            }
            CurrentSurfaceTexture::Outdated => {
                self.configure();
                return Ok(None);
            }
            CurrentSurfaceTexture::Lost => return Err(GpuError::SurfaceLost),
            CurrentSurfaceTexture::Validation => {
                return Err(GpuError::Validation);
            }
        };

        let texture_view =
            surface_texture.texture.create_view(&Default::default());

        Ok(Some(Frame {
            surface_texture,
            texture_view,
            reconfigure,
        }))
    }

    pub fn render_pass(
        &self,
        frame: Frame,
        background: Color,
        draw: impl FnOnce(&mut RenderPass),
    ) {
        let [r, g, b, a] = background.linear().map(f64::from);
        let mut encoder =
            self.device.create_command_encoder(&Default::default());

        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &frame.texture_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(ClearColor { r, g, b, a }),
                        store: StoreOp::Store,
                    },
                })],
                ..Default::default()
            });

            draw(&mut pass);
        }

        self.queue.submit([encoder.finish()]);
        self.present(frame);
    }

    fn present(&self, frame: Frame) {
        let reconfigure = frame.reconfigure;

        self.queue.present(frame.surface_texture);

        if reconfigure {
            self.configure();
        }
    }
}
