use engine_common::vector::Vec2;

/// A screen rectangle outside of which nothing is drawn.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Clip {
    /// Top left before rotation, logical pixels
    pub position: Vec2,
    /// Logical pixels
    pub size: Vec2,
    /// Clockwise around the center, radians
    pub rotation: f32,
}
