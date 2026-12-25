use wgpu::util::{DeviceExt, TextureDataOrder};
use wgpu::{
    Extent3d, FilterMode, Sampler, SamplerDescriptor, TexelCopyBufferLayout,
    Texture, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
};

use crate::gpu::Gpu;

impl Gpu {
    pub fn texture(&self, width: u32, height: u32, rgba: &[u8]) -> Texture {
        let descriptor = TextureDescriptor {
            label: None,
            size: Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8UnormSrgb,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        };

        self.device.create_texture_with_data(
            &self.queue,
            &descriptor,
            TextureDataOrder::LayerMajor,
            rgba,
        )
    }

    pub fn write_texture(&self, texture: &Texture, rgba: &[u8]) {
        let size = texture.size();

        self.queue.write_texture(
            texture.as_image_copy(),
            rgba,
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(size.width * 4),
                rows_per_image: Some(size.height),
            },
            size,
        );
    }

    pub fn sampler(&self) -> Sampler {
        self.device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Nearest,
            min_filter: FilterMode::Nearest,
            ..Default::default()
        })
    }
}
