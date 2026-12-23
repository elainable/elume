use std::sync::Arc;

use winit::error::EventLoopError;
use winit::event_loop::EventLoop;

use crate::platform::platform_runner::PlatformRunner;

pub use winit::window::Window;

pub mod platform_runner;

pub trait App {
    fn start(&mut self, window: Arc<Window>);
    fn resize(&mut self, width: u32, height: u32);
    fn frame(&mut self, dt: f32);
}

pub fn run(title: &str, app: impl App) -> Result<(), EventLoopError> {
    let event_loop = EventLoop::new()?;
    let mut runner = PlatformRunner::new(title, app);

    event_loop.run_app(&mut runner)
}
