use std::sync::Arc;

use wgpu::PresentMode;
use winit::window::Window;

use crate::gpu::Gpu;
use crate::gpu::gpu_error::GpuError;

impl Gpu {
    pub fn resize(&mut self, width: u32, height: u32) {
        self.surface_config.width = width;
        self.surface_config.height = height;
        self.configure();
    }

    pub fn set_vsync(&mut self, vsync: bool) {
        self.surface_config.present_mode = if vsync {
            PresentMode::AutoVsync
        } else {
            PresentMode::AutoNoVsync
        };
        self.configure();
    }

    pub fn recreate_surface(
        &mut self,
        window: Arc<Window>,
    ) -> Result<(), GpuError> {
        self.surface = self.instance.create_surface(window)?;
        self.configure();

        Ok(())
    }

    pub(super) fn has_size(&self) -> bool {
        self.surface_config.width > 0 && self.surface_config.height > 0
    }

    pub(super) fn configure(&self) {
        if self.has_size() {
            self.surface.configure(&self.device, &self.surface_config);
        }
    }
}
