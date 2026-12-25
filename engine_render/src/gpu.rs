use std::sync::Arc;

use wgpu::{
    Device, Instance, InstanceDescriptor, PresentMode, Queue,
    RequestAdapterOptions, Surface, SurfaceConfiguration,
};
use winit::window::Window;

use crate::gpu::gpu_error::GpuError;

pub(crate) mod gpu_buffer;
pub mod gpu_error;
pub(crate) mod gpu_frame;
pub(crate) mod gpu_pipeline;
pub(crate) mod gpu_surface;
pub(crate) mod gpu_texture;

pub(crate) struct Gpu {
    instance: Instance,
    surface: Surface<'static>,
    pub(crate) surface_config: SurfaceConfiguration,
    pub(crate) device: Device,
    pub(crate) queue: Queue,
}

impl Gpu {
    pub async fn new(window: Arc<Window>) -> Result<Self, GpuError> {
        let size = window.inner_size();
        let instance = Instance::new(
            InstanceDescriptor::new_with_display_handle_from_env(Box::new(
                window.clone(),
            )),
        );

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
            .ok_or(GpuError::UnsupportedSurface)?;

        if let Some(format) = surface
            .get_capabilities(&adapter)
            .formats
            .iter()
            .find(|f| f.has_srgb_suffix())
        {
            surface_config.format = *format;
        }

        surface_config.present_mode = PresentMode::AutoVsync;
        surface_config.desired_maximum_frame_latency = 1;

        let gpu = Self {
            instance,
            surface,
            surface_config,
            device,
            queue,
        };

        gpu.configure();

        Ok(gpu)
    }
}
