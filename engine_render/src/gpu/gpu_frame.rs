use wgpu::{CurrentSurfaceTexture, SurfaceTexture, TextureView};

use crate::gpu::GPU;
use crate::gpu::gpu_error::GPUError;

pub struct Frame {
    pub texture_view: TextureView,
    surface_texture: SurfaceTexture,
    reconfigure: bool,
}

impl GPU {
    pub fn frame(&self) -> Result<Option<Frame>, GPUError> {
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
            CurrentSurfaceTexture::Lost => return Err(GPUError::SurfaceLost),
            CurrentSurfaceTexture::Validation => {
                return Err(GPUError::Validation);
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

    pub fn present(&self, frame: Frame) {
        let reconfigure = frame.reconfigure;

        self.queue.present(frame.surface_texture);

        if reconfigure {
            self.configure();
        }
    }
}
