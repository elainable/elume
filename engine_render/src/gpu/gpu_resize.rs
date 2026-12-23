use crate::gpu::GPU;

impl GPU {
    pub fn resize(&mut self, width: u32, height: u32) {
        self.surface_config.width = width;
        self.surface_config.height = height;
        self.configure();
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
