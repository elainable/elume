use winit::event_loop::EventLoop;

use crate::platform::platform_config::PlatformConfig;
use crate::platform::platform_error::PlatformError;
use crate::platform::platform_input::PlatformInput;
use crate::platform::platform_runner::PlatformRunner;
use crate::platform::platform_time::PlatformTime;
use crate::platform::platform_window::PlatformWindow;

pub mod platform_config;
pub mod platform_error;
pub mod platform_input;
pub mod platform_runner;
pub mod platform_time;
pub mod platform_window;

/// 매 프레임 [`App`]에 넘어가는 창, 시간, 입력.
pub struct Platform {
    pub window: PlatformWindow,
    pub time: PlatformTime,
    pub input: PlatformInput,
    exit: bool,
}

impl Platform {
    /// 이번 프레임이 끝나면 루프를 끝낸다.
    pub fn exit(&mut self) {
        self.exit = true;
    }
}

/// 창 위에서 도는 앱.
pub trait App {
    /// 창이 처음 만들어졌을 때 한 번.
    fn start(&mut self, platform: &mut Platform);

    /// 창 크기가 바뀌었을 때, 물리 픽셀.
    fn resize(&mut self, width: u32, height: u32);

    /// 매 프레임.
    fn frame(&mut self, platform: &mut Platform);
}

/// 창을 띄우고 닫힐 때까지 `app`을 돌린 뒤 돌려준다.
pub fn run<A: App>(config: PlatformConfig, app: A) -> Result<A, PlatformError> {
    let event_loop = EventLoop::new()?;
    let mut runner = PlatformRunner::new(config, app);

    event_loop.run_app(&mut runner)?;
    runner.finish()
}
