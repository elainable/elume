use std::sync::Arc;

use winit::dpi::LogicalSize;
use winit::window::{Fullscreen, Window};

use engine_common::vector::Vec2;

/// 앱이 띄운 창 하나.
#[derive(Clone)]
pub struct PlatformWindow {
    window: Arc<Window>,
}

impl PlatformWindow {
    pub(crate) fn new(window: Arc<Window>) -> Self {
        Self { window }
    }

    /// render에 넘길 winit 창.
    pub fn handle(&self) -> Arc<Window> {
        self.window.clone()
    }

    pub fn set_title(&self, title: &str) {
        self.window.set_title(title);
    }

    /// 논리 픽셀.
    pub fn size(&self) -> Vec2 {
        let size = self.window.inner_size().to_logical::<f32>(self.scale());

        Vec2::new(size.width, size.height)
    }

    /// 논리 픽셀. 플랫폼에 따라 무시되거나 다음 프레임에 바뀐다.
    pub fn set_size(&self, size: Vec2) {
        let _ = self
            .window
            .request_inner_size(LogicalSize::new(size.x, size.y));
    }

    /// 논리 픽셀 하나가 물리 픽셀 몇 개인지. Retina는 2.
    pub fn scale(&self) -> f64 {
        self.window.scale_factor()
    }

    pub fn fullscreen(&self) -> bool {
        self.window.fullscreen().is_some()
    }

    /// 지금 모니터에서 테두리 없는 전체 화면.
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
