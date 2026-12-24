use engine_common::vector::Vec2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextureId {
    pub index: u32,
    pub size: Vec2,
}
