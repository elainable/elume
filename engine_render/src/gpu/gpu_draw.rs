use wgpu::{
    Color as GPUColor, LoadOp, Operations, RenderPassColorAttachment,
    RenderPassDescriptor, StoreOp,
};

use engine_core::draw::draw_rect::Rect;
use engine_core::draw::{DrawCommand, DrawList};

use crate::gpu::GPU;
use crate::gpu::gpu_frame::Frame;
use crate::gpu::gpu_rect::linear;

impl GPU {
    /// 배경색으로 지우고 목록을 넣은 순서대로 그린다
    pub fn draw(&mut self, frame: &Frame, list: &DrawList) {
        let rects: Vec<Rect> = list
            .commands
            .iter()
            .map(|command| match command {
                DrawCommand::Rect(rect) => *rect,
            })
            .collect();
        let screen = (self.surface_config.width, self.surface_config.height);

        self.rect.upload(&self.device, &self.queue, screen, &rects);

        let background = linear(list.background);
        let mut encoder =
            self.device.create_command_encoder(&Default::default());

        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &frame.texture_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(GPUColor {
                            r: background[0] as f64,
                            g: background[1] as f64,
                            b: background[2] as f64,
                            a: background[3] as f64,
                        }),
                        store: StoreOp::Store,
                    },
                })],
                ..Default::default()
            });

            self.rect.draw(&mut pass);
        }

        self.queue.submit([encoder.finish()]);
    }
}
