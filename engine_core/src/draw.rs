use crate::color::Color;
use crate::draw::draw_rect::Rect;

pub mod draw_rect;

pub enum DrawCommand {
    Rect(Rect),
}

/// 한 프레임에 그릴 것들, 넣은 순서대로 그린다
pub struct DrawList {
    pub background: Color,
    pub commands: Vec<DrawCommand>,
}

impl DrawList {
    pub fn new() -> Self {
        Self {
            background: Color::BLACK,
            commands: Vec::new(),
        }
    }

    pub fn rect(&mut self, rect: Rect) {
        self.commands.push(DrawCommand::Rect(rect));
    }

    pub fn clear(&mut self) {
        self.commands.clear();
    }
}

impl Default for DrawList {
    fn default() -> Self {
        Self::new()
    }
}
