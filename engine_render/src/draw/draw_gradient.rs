use engine_common::color::Color;
use engine_common::vector::Vec2;

/// Fades the color of each item into another across the item's own box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gradient {
    /// sRGB, reached at the far end
    pub color: Color,
    /// Clockwise, radians; 0 runs left to right
    pub rotation: f32,
    /// Fraction of the box the middle of the fade moves by
    pub offset: Vec2,
}
