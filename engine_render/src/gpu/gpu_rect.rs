use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BindingType, BlendState, Buffer, BufferBindingType,
    BufferDescriptor, BufferUsages, ColorTargetState, ColorWrites, Device,
    FragmentState, PipelineLayoutDescriptor, Queue, RenderPass, RenderPipeline,
    RenderPipelineDescriptor, ShaderStages, TextureFormat, VertexAttribute,
    VertexBufferLayout, VertexState, VertexStepMode,
};

use engine_core::color::Color;
use engine_core::draw::draw_rect::Rect;

// position, size, color
const INSTANCE_ATTRIBUTES: [VertexAttribute; 3] =
    wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4];
const INSTANCE_SIZE: u64 = 8 * 4;

pub struct RectPipeline {
    pipeline: RenderPipeline,
    screen: Buffer,
    bind_group: BindGroup,
    instances: Buffer,
    count: u32,
}

impl RectPipeline {
    pub fn new(device: &Device, format: TextureFormat) -> Self {
        let shader =
            device.create_shader_module(wgpu::include_wgsl!("gpu_rect.wgsl"));
        let bind_group_layout =
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: Some("rect"),
                entries: &[BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::VERTEX,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });
        let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("rect"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let pipeline =
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some("rect"),
                layout: Some(&layout),
                vertex: VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[Some(VertexBufferLayout {
                        array_stride: INSTANCE_SIZE,
                        step_mode: VertexStepMode::Instance,
                        attributes: &INSTANCE_ATTRIBUTES,
                    })],
                },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(FragmentState {
                    module: &shader,
                    entry_point: Some("fs_main"),
                    compilation_options: Default::default(),
                    targets: &[Some(ColorTargetState {
                        format,
                        blend: Some(BlendState::ALPHA_BLENDING),
                        write_mask: ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            });

        // WGSL uniform 구조체는 16바이트 단위다
        let screen = device.create_buffer(&BufferDescriptor {
            label: Some("rect screen"),
            size: 16,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("rect"),
            layout: &bind_group_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: screen.as_entire_binding(),
            }],
        });
        let instances = instance_buffer(device, 64);

        Self {
            pipeline,
            screen,
            bind_group,
            instances,
            count: 0,
        }
    }

    /// 사각형들을 GPU 버퍼에 올린다. 모자라면 버퍼를 두 배씩 키운다
    pub fn upload(
        &mut self,
        device: &Device,
        queue: &Queue,
        screen: (u32, u32),
        rects: &[Rect],
    ) {
        let screen = [screen.0 as f32, screen.1 as f32, 0.0, 0.0];

        queue.write_buffer(&self.screen, 0, &to_bytes(&screen));

        let needed = rects.len() as u64 * INSTANCE_SIZE;

        if needed > self.instances.size() {
            let capacity = rects.len().next_power_of_two() as u64;

            self.instances = instance_buffer(device, capacity);
        }

        let mut data = Vec::with_capacity(rects.len() * 8);

        for rect in rects {
            let color = linear(rect.color);

            data.extend_from_slice(&[
                rect.position.x,
                rect.position.y,
                rect.size.x,
                rect.size.y,
                color[0],
                color[1],
                color[2],
                color[3],
            ]);
        }

        queue.write_buffer(&self.instances, 0, &to_bytes(&data));
        self.count = rects.len() as u32;
    }

    pub fn draw(&self, pass: &mut RenderPass) {
        if self.count == 0 {
            return;
        }

        let bytes = self.count as u64 * INSTANCE_SIZE;

        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.set_vertex_buffer(0, self.instances.slice(..bytes));
        pass.draw(0..6, 0..self.count);
    }
}

fn instance_buffer(device: &Device, capacity: u64) -> Buffer {
    device.create_buffer(&BufferDescriptor {
        label: Some("rect instances"),
        size: capacity * INSTANCE_SIZE,
        usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn to_bytes(floats: &[f32]) -> Vec<u8> {
    floats.iter().flat_map(|f| f.to_ne_bytes()).collect()
}

/// 사용자는 sRGB로 색을 주고, sRGB surface는 선형 색을 받는다
pub fn linear(color: Color) -> [f32; 4] {
    let channel = |c: f32| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };

    [
        channel(color.r),
        channel(color.g),
        channel(color.b),
        color.a,
    ]
}
