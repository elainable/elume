//! elume: Luau 런타임. `elume <게임 폴더>`로 Luau 스크립트를 실행하고,
//! 엔진 크레이트들을 Luau 라이브러리(gfx, input, audio 등)로 붙여 게임 루프를 돌린다.

use std::sync::Arc;

use engine_platform::platform::{self, App, Window};
use engine_render::gpu::GPU;
use engine_render::gpu::gpu_error::GPUError;

struct Elume {
    window: Option<Arc<Window>>,
    gpu: Option<GPU>,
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

    fn frame(&mut self, _dt: f32) {
        let Some(gpu) = &self.gpu else {
            return;
        };

        match gpu.frame() {
            Ok(Some(frame)) => gpu.present(frame),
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
    };

    if let Err(e) = platform::run("elume", app) {
        eprintln!("{e}");
    }
}
