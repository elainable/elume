use std::sync::Arc;

use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::window::{Window, WindowId};

use crate::platform::platform_config::PlatformConfig;
use crate::platform::platform_error::PlatformError;
use crate::platform::platform_input::PlatformInput;
use crate::platform::platform_time::PlatformTime;
use crate::platform::platform_window::PlatformWindow;
use crate::platform::{App, Platform};

pub struct PlatformRunner<A: App> {
    app: A,
    config: PlatformConfig,
    platform: Option<Platform>,
    error: Option<PlatformError>,
}

impl<A: App> PlatformRunner<A> {
    pub fn new(config: PlatformConfig, app: A) -> Self {
        Self {
            app,
            config,
            platform: None,
            error: None,
        }
    }

    pub fn finish(self) -> Result<A, PlatformError> {
        match self.error {
            Some(e) => Err(e),
            None => Ok(self.app),
        }
    }

    fn frame(&mut self, event_loop: &ActiveEventLoop) {
        let Some(platform) = &mut self.platform else {
            return;
        };

        platform.time.tick();
        self.app.frame(platform);
        platform.input.end_frame();

        if platform.exit {
            return event_loop.exit();
        }

        match platform.time.next_frame() {
            Some(next) => {
                event_loop.set_control_flow(ControlFlow::WaitUntil(next));
            }
            None => {
                event_loop.set_control_flow(ControlFlow::Wait);
                platform.window.request_redraw();
            }
        }
    }
}

impl<A: App> ApplicationHandler for PlatformRunner<A> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.platform.is_some() {
            return;
        }

        let size = LogicalSize::new(self.config.size.x, self.config.size.y);
        let attributes = Window::default_attributes()
            .with_title(&self.config.title)
            .with_inner_size(size)
            .with_resizable(self.config.resizable);
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(e) => {
                self.error = Some(PlatformError::CreateWindow(e));
                return event_loop.exit();
            }
        };
        let mut platform = Platform {
            window: PlatformWindow::new(window),
            time: PlatformTime::new(),
            input: PlatformInput::default(),
            exit: false,
        };

        self.app.start(&mut platform);
        platform.time.restart();
        platform.window.request_redraw();
        self.platform = Some(platform);
    }

    fn new_events(&mut self, _: &ActiveEventLoop, cause: StartCause) {
        if let StartCause::ResumeTimeReached { .. } = cause
            && let Some(platform) = &self.platform
        {
            platform.window.request_redraw();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                self.app.resize(size.width, size.height);
            }
            WindowEvent::RedrawRequested => self.frame(event_loop),
            event => {
                if let Some(platform) = &mut self.platform {
                    let scale = platform.window.scale();

                    platform.input.handle(&event, scale);
                }
            }
        }
    }
}
