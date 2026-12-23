use crate::color::Color;
use crate::vector::Vec2;

/// 왼쪽 위가 (0, 0)이고 아래로 y가 커지는 픽셀 좌표
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub position: Vec2,
    pub size: Vec2,
    pub color: Color,
}
