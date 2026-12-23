use std::sync::Arc;
use std::time::Instant;

use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowId};

use crate::platform::App;

pub struct PlatformRunner<A: App> {
    app: A,
    title: String,
    window: Option<Arc<Window>>,
    last_frame: Instant,
}

impl<A: App> PlatformRunner<A> {
    pub fn new(title: &str, app: A) -> Self {
        Self {
            app,
            title: title.to_string(),
            window: None,
            last_frame: Instant::now(),
        }
    }
}

impl<A: App> ApplicationHandler for PlatformRunner<A> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let attributes = Window::default_attributes().with_title(&self.title);
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(e) => {
                eprintln!("cannot create window: {e}");
                event_loop.exit();
                return;
            }
        };

        self.app.start(window.clone());
        self.last_frame = Instant::now();
        window.request_redraw();
        self.window = Some(window);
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
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = (now - self.last_frame).as_secs_f32();

                self.last_frame = now;
                self.app.frame(dt);

                // 바로 다음 프레임을 요청하고 속도는 vsync에 맡긴다
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }
}
