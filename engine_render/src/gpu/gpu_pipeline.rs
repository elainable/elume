use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout,
    BindingResource, BlendState, ColorTargetState, ColorWrites, FragmentState,
    RenderPipeline, RenderPipelineDescriptor, ShaderModuleDescriptor,
    ShaderSource, VertexBufferLayout, VertexState,
};

use crate::gpu::Gpu;

impl Gpu {
    pub fn pipeline(
        &self,
        shader: &str,
        instance: VertexBufferLayout,
    ) -> RenderPipeline {
        let module = self.device.create_shader_module(ShaderModuleDescriptor {
            label: None,
            source: ShaderSource::Wgsl(shader.into()),
        });

        self.device
            .create_render_pipeline(&RenderPipelineDescriptor {
                label: None,
                layout: None,
                vertex: VertexState {
                    module: &module,
                    entry_point: None,
                    compilation_options: Default::default(),
                    buffers: &[Some(instance)],
                },
                fragment: Some(FragmentState {
                    module: &module,
                    entry_point: None,
                    compilation_options: Default::default(),
                    targets: &[Some(ColorTargetState {
                        format: self.surface_config.format,
                        blend: Some(BlendState::ALPHA_BLENDING),
                        write_mask: ColorWrites::ALL,
                    })],
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
    }

    pub fn bind_group(
        &self,
        layout: &BindGroupLayout,
        resources: &[BindingResource],
    ) -> BindGroup {
        let entries: Vec<BindGroupEntry> = (0..)
            .zip(resources)
            .map(|(binding, resource)| BindGroupEntry {
                binding,
                resource: resource.clone(),
            })
            .collect();

        self.device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout,
            entries: &entries,
        })
    }
}
