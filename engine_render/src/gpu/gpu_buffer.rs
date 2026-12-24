use wgpu::{Buffer, BufferDescriptor, BufferUsages};

use crate::gpu::Gpu;

impl Gpu {
    pub fn buffer(&self, usage: BufferUsages, size: usize) -> Buffer {
        self.device.create_buffer(&BufferDescriptor {
            label: None,
            size: size as u64,
            usage: usage | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    pub fn write_buffer(&self, buffer: &Buffer, bytes: &[u8]) {
        self.queue.write_buffer(buffer, 0, bytes);
    }
}
