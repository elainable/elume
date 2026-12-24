use std::marker::PhantomData;
use std::mem::size_of;

use bytemuck::Pod;
use wgpu::{
    BindingResource, Buffer, BufferDescriptor, BufferSlice, BufferUsages,
};

use crate::gpu::Gpu;

pub struct GpuBuffer<T> {
    buffer: Buffer,
    usage: BufferUsages,
    item: PhantomData<T>,
}

impl<T: Pod> GpuBuffer<T> {
    pub fn new(gpu: &Gpu, usage: BufferUsages, capacity: usize) -> Self {
        Self {
            buffer: create::<T>(gpu, usage, capacity),
            usage,
            item: PhantomData,
        }
    }

    pub fn write(&mut self, gpu: &Gpu, items: &[T]) {
        let bytes: &[u8] = bytemuck::cast_slice(items);

        if bytes.len() as u64 > self.buffer.size() {
            self.buffer =
                create::<T>(gpu, self.usage, items.len().next_power_of_two());
        }

        if !bytes.is_empty() {
            gpu.queue.write_buffer(&self.buffer, 0, bytes);
        }
    }

    pub fn slice(&self) -> BufferSlice<'_> {
        self.buffer.slice(..)
    }

    pub fn binding(&self) -> BindingResource<'_> {
        self.buffer.as_entire_binding()
    }
}

fn create<T>(gpu: &Gpu, usage: BufferUsages, capacity: usize) -> Buffer {
    gpu.device.create_buffer(&BufferDescriptor {
        label: None,
        size: (capacity * size_of::<T>()) as u64,
        usage: usage | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
