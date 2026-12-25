use engine_common::vector::Vec2;

#[derive(Debug, Clone, Copy, Default)]
pub struct FontGlyph {
    pub atlas_position: Vec2,
    pub size: Vec2,
    pub offset: Vec2,
    pub advance: f32,
}
