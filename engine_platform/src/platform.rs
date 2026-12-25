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

/// The window, time and input passed to [`App`] every frame.
pub struct Platform {
    pub window: PlatformWindow,
    pub time: PlatformTime,
    pub input: PlatformInput,
    exit: bool,
}

impl Platform {
    /// Ends the loop after this frame.
    pub fn exit(&mut self) {
        self.exit = true;
    }
}

/// An app running on the window.
pub trait App {
    /// Called once when the window is first created.
    fn start(&mut self, platform: &mut Platform);

    /// Called when the window is resized, in physical pixels.
    fn resize(&mut self, width: u32, height: u32);

    /// Called every frame.
    fn frame(&mut self, platform: &mut Platform);
}

/// Opens the window, runs `app` until it closes, then returns it.
pub fn run<A: App>(config: PlatformConfig, app: A) -> Result<A, PlatformError> {
    let event_loop = EventLoop::new()?;
    let mut runner = PlatformRunner::new(config, app);

    event_loop.run_app(&mut runner)?;
    runner.finish()
}
