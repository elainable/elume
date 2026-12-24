use std::mem::size_of;

use wgpu::{Buffer, BufferSlice, BufferUsages};

use crate::gpu::Gpu;
use crate::renderer::renderer_quad::quad_instance::QuadInstance;

pub struct QuadBuffer {
    buffer: Buffer,
}

impl QuadBuffer {
    pub fn new(gpu: &Gpu) -> Self {
        Self {
            buffer: create(gpu, 256),
        }
    }

    pub fn write(&mut self, gpu: &Gpu, instances: &[QuadInstance]) {
        let bytes: &[u8] = bytemuck::cast_slice(instances);

        if bytes.len() as u64 > self.buffer.size() {
            self.buffer = create(gpu, instances.len().next_power_of_two());
        }

        gpu.write_buffer(&self.buffer, bytes);
    }

    pub fn slice(&self) -> BufferSlice<'_> {
        self.buffer.slice(..)
    }
}

fn create(gpu: &Gpu, count: usize) -> Buffer {
    gpu.buffer(BufferUsages::VERTEX, count * size_of::<QuadInstance>())
}
