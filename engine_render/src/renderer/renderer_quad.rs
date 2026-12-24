use bytemuck::{Pod, Zeroable};
use wgpu::{
    BindGroup, BindGroupLayout, BufferUsages, RenderPass, RenderPipeline,
};

use engine_common::vector::Vec2;

use crate::draw::draw_quad::Quad;
use crate::gpu::Gpu;
use crate::gpu::gpu_buffer::GpuBuffer;
use crate::renderer::renderer_quad::quad_batch::QuadBatch;
use crate::renderer::renderer_quad::quad_instance::QuadInstance;
use crate::renderer::renderer_texture::TextureStore;

pub mod quad_batch;
pub mod quad_instance;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Screen {
    size: [f32; 2],
    _padding: [f32; 2],
}

pub struct QuadPipeline {
    pipeline: RenderPipeline,
    view: BindGroup,
    screen: GpuBuffer<Screen>,
    instances: GpuBuffer<QuadInstance>,
    batches: Vec<QuadBatch>,
}

impl QuadPipeline {
    pub fn new(gpu: &Gpu) -> Self {
        let pipeline = gpu.pipeline(
            include_str!("renderer_quad/quad_shader.wgsl"),
            QuadInstance::layout(),
        );
        let screen = GpuBuffer::new(gpu, BufferUsages::UNIFORM, 1);
        let view = gpu.bind_group(
            &pipeline.get_bind_group_layout(0),
            &[screen.binding()],
        );

        Self {
            pipeline,
            view,
            screen,
            instances: GpuBuffer::new(gpu, BufferUsages::VERTEX, 256),
            batches: Vec::new(),
        }
    }

    pub fn texture_layout(&self) -> BindGroupLayout {
        self.pipeline.get_bind_group_layout(1)
    }

    pub fn upload(&mut self, gpu: &Gpu, screen_size: Vec2, quads: &[Quad]) {
        let screen = Screen {
            size: screen_size.into(),
            _padding: [0.0; 2],
        };
        let instances: Vec<QuadInstance> =
            quads.iter().map(QuadInstance::from).collect();

        self.screen.write(gpu, &[screen]);
        self.instances.write(gpu, &instances);
        self.batches = QuadBatch::group(quads);
    }

    pub fn draw(&self, pass: &mut RenderPass, textures: &TextureStore) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.view, &[]);
        pass.set_vertex_buffer(0, self.instances.slice());

        for batch in &self.batches {
            pass.set_bind_group(1, textures.bind_group(batch.texture), &[]);
            pass.draw(0..6, batch.range.clone());
        }
    }
}
