use mlua::{UserData, UserDataFields};

use engine_common::vector::Vec2;
use engine_render::draw::draw_sprite::Region;
use engine_render::texture::TextureId;

#[derive(Debug, Clone, Copy)]
pub struct GfxImage {
    pub texture: TextureId,
    pub region: Option<Region>,
}

impl GfxImage {
    pub fn size(&self) -> Vec2 {
        self.region.map_or(self.texture.size, |region| region.size)
    }

    pub fn region(&self, position: Vec2, size: Vec2) -> Self {
        let origin = self
            .region
            .map_or(Vec2::new(0.0, 0.0), |region| region.position);

        Self {
            texture: self.texture,
            region: Some(Region {
                position: origin + position,
                size,
            }),
        }
    }
}

impl UserData for GfxImage {
    fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
        fields.add_field_method_get("width", |_, image| Ok(image.size().x));
        fields.add_field_method_get("height", |_, image| Ok(image.size().y));
    }
}
