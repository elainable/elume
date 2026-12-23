//! elume: Luau 런타임. `elume <게임 폴더>`로 Luau 스크립트를 실행하고,
//! 엔진 크레이트들을 Luau 라이브러리(gfx, input, audio 등)로 붙여 게임 루프를 돌린다.

use std::sync::Arc;

use engine_core::color::Color;
use engine_core::draw::DrawList;
use engine_core::draw::draw_rect::Rect;
use engine_core::vector::Vec2;
use engine_platform::platform::{self, App, Window};
use engine_render::gpu::GPU;
use engine_render::gpu::gpu_error::GPUError;

struct Elume {
    window: Option<Arc<Window>>,
    gpu: Option<GPU>,
    draw_list: DrawList,
    time: f32,
}

impl Elume {
    fn create_gpu(&mut self) {
        let Some(window) = self.window.clone() else {
            return;
        };

        self.gpu = match pollster::block_on(GPU::new(window)) {
            Ok(gpu) => Some(gpu),
            Err(e) => {
                eprintln!("{e}");
                None
            }
        };
    }
}

impl Elume {
    // Luau를 붙이기 전까지 render를 확인하는 임시 장면
    fn fill_draw_list(&mut self) {
        let x = 200.0 + self.time.sin() * 150.0;

        self.draw_list.clear();
        self.draw_list.background = Color::rgb(0.1, 0.1, 0.12);
        self.draw_list.rect(Rect {
            position: Vec2::new(100.0, 100.0),
            size: Vec2::new(200.0, 120.0),
            color: Color::rgb(0.9, 0.3, 0.4),
        });
        self.draw_list.rect(Rect {
            position: Vec2::new(x, 300.0),
            size: Vec2::new(80.0, 80.0),
            color: Color::rgba(0.3, 0.7, 1.0, 0.8),
        });
    }
}

impl App for Elume {
    fn start(&mut self, window: Arc<Window>) {
        self.window = Some(window);
        self.create_gpu();
    }

    fn resize(&mut self, width: u32, height: u32) {
        if let Some(gpu) = &mut self.gpu {
            gpu.resize(width, height);
        }
    }

    fn frame(&mut self, dt: f32) {
        self.time += dt;
        self.fill_draw_list();

        let Some(gpu) = &mut self.gpu else {
            return;
        };

        match gpu.frame() {
            Ok(Some(frame)) => {
                gpu.draw(&frame, &self.draw_list);
                gpu.present(frame);
            }
            Ok(None) => {}
            Err(GPUError::SurfaceLost) => self.create_gpu(),
            Err(e) => eprintln!("{e}"),
        }
    }
}

fn main() {
    let app = Elume {
        window: None,
        gpu: None,
        draw_list: DrawList::new(),
        time: 0.0,
    };

    if let Err(e) = platform::run("elume", app) {
        eprintln!("{e}");
    }
}
