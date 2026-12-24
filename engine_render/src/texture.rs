use engine_common::vector::Vec2;

/// [`Renderer::texture`](crate::renderer::Renderer::texture)가 돌려주는 핸들.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextureId {
    pub index: u32,
    /// 텍스처 픽셀
    pub size: Vec2,
}
