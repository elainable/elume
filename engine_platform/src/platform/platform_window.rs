use std::sync::Arc;

use winit::dpi::LogicalSize;
use winit::window::{Fullscreen, Window};

use engine_common::vector::Vec2;

/// The window the app opened.
#[derive(Clone)]
pub struct PlatformWindow {
    window: Arc<Window>,
}

impl PlatformWindow {
    pub(crate) fn new(window: Arc<Window>) -> Self {
        Self { window }
    }

    /// The winit window to hand to the renderer.
    pub fn handle(&self) -> Arc<Window> {
        self.window.clone()
    }

    pub fn set_title(&self, title: &str) {
        self.window.set_title(title);
    }

    /// Size in logical pixels.
    pub fn size(&self) -> Vec2 {
        let size = self.window.inner_size().to_logical::<f32>(self.scale());

        Vec2::new(size.width, size.height)
    }

    /// Logical pixels. Some platforms ignore it or apply it on the next frame.
    pub fn set_size(&self, size: Vec2) {
        let _ = self
            .window
            .request_inner_size(LogicalSize::new(size.x, size.y));
    }

    /// Physical pixels per logical pixel. 2 on Retina.
    pub fn scale(&self) -> f64 {
        self.window.scale_factor()
    }

    pub fn fullscreen(&self) -> bool {
        self.window.fullscreen().is_some()
    }

    /// Borderless fullscreen on the current monitor.
    pub fn set_fullscreen(&self, fullscreen: bool) {
        self.window
            .set_fullscreen(fullscreen.then_some(Fullscreen::Borderless(None)));
    }

    pub fn set_cursor_visible(&self, visible: bool) {
        self.window.set_cursor_visible(visible);
    }

    pub(crate) fn request_redraw(&self) {
        self.window.request_redraw();
    }
}
