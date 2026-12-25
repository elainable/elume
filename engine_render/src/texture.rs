use engine_common::vector::Vec2;

/// A handle returned by [`Renderer::texture`](crate::renderer::Renderer::texture).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextureId {
    pub index: u32,
    /// Texture pixels
    pub size: Vec2,
}
