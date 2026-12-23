use std::sync::Arc;

use wgpu::{
    Device, Instance, InstanceDescriptor, PresentMode, Queue,
    RequestAdapterOptions, Surface, SurfaceConfiguration,
};
use winit::window::Window;

use crate::gpu::gpu_error::GPUError;
use crate::gpu::gpu_rect::RectPipeline;

pub mod gpu_draw;
pub mod gpu_error;
pub mod gpu_frame;
pub mod gpu_rect;
pub mod gpu_resize;

pub struct GPU {
    instance: Instance,
    surface: Surface<'static>,
    surface_config: SurfaceConfiguration,
    device: Device,
    queue: Queue,
    rect: RectPipeline,
}

impl GPU {
    pub async fn new(window: Arc<Window>) -> Result<Self, GPUError> {
        let size = window.inner_size();
        let instance =
            Instance::new(InstanceDescriptor::new_with_display_handle(
                Box::new(window.clone()),
            ));

        let surface = instance.create_surface(window)?;
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await?;

        let (device, queue) =
            adapter.request_device(&Default::default()).await?;

        let mut surface_config = surface
            .get_default_config(&adapter, size.width, size.height)
            .ok_or(GPUError::UnsupportedSurface)?;

        if let Some(format) = surface
            .get_capabilities(&adapter)
            .formats
            .iter()
            .find(|f| f.has_srgb_suffix())
        {
            surface_config.format = *format;
        }

        surface_config.present_mode = PresentMode::AutoVsync;

        let rect = RectPipeline::new(&device, surface_config.format);
        let gpu = Self {
            instance,
            surface,
            surface_config,
            device,
            queue,
            rect,
        };

        gpu.configure();

        Ok(gpu)
    }
}
