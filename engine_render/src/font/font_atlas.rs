use std::collections::HashMap;

use engine_common::vector::Vec2;

use crate::font::font_atlas::atlas_shelf::AtlasShelf;
use crate::font::font_glyph::FontGlyph;
use crate::texture::TextureId;

pub mod atlas_shelf;

pub const ATLAS_SIZE: u32 = 1024;

pub struct FontAtlas {
    pub texture: TextureId,
    pub pixels: Vec<u8>,
    pub dirty: bool,
    shelf: AtlasShelf,
    glyphs: HashMap<(char, u32), FontGlyph>,
}

impl FontAtlas {
    pub fn new(texture: TextureId) -> Self {
        Self {
            texture,
            pixels: vec![0; (ATLAS_SIZE * ATLAS_SIZE * 4) as usize],
            dirty: false,
            shelf: AtlasShelf::default(),
            glyphs: HashMap::new(),
        }
    }

    pub fn glyph(
        &mut self,
        face: &fontdue::Font,
        c: char,
        px: f32,
    ) -> FontGlyph {
        if let Some(glyph) = self.glyphs.get(&(c, px.to_bits())) {
            return *glyph;
        }

        let (metrics, coverage) = face.rasterize(c, px);
        let (width, height) = (metrics.width as u32, metrics.height as u32);
        let mut glyph = FontGlyph {
            advance: metrics.advance_width,
            ..Default::default()
        };

        if let Some(position) = self.place(width, height) {
            glyph.atlas_position =
                Vec2::new(position.0 as f32, position.1 as f32);
            glyph.size = Vec2::new(width as f32, height as f32);
            glyph.offset = Vec2::new(
                metrics.xmin as f32,
                (metrics.ymin + metrics.height as i32) as f32,
            );
            self.write(position, width, &coverage);
        }

        self.glyphs.insert((c, px.to_bits()), glyph);
        glyph
    }

    fn place(&mut self, width: u32, height: u32) -> Option<(u32, u32)> {
        if width == 0 || height == 0 {
            return None;
        }

        if let Some(position) = self.shelf.place(ATLAS_SIZE, width, height) {
            return Some(position);
        }

        self.clear();
        self.shelf.place(ATLAS_SIZE, width, height)
    }

    fn write(&mut self, (x, y): (u32, u32), width: u32, coverage: &[u8]) {
        for (row, line) in (y..).zip(coverage.chunks(width as usize)) {
            for (column, alpha) in (x..).zip(line) {
                let index = ((row * ATLAS_SIZE + column) * 4) as usize;

                self.pixels[index..index + 4]
                    .copy_from_slice(&[255, 255, 255, *alpha]);
            }
        }

        self.dirty = true;
    }

    fn clear(&mut self) {
        self.pixels.fill(0);
        self.shelf = AtlasShelf::default();
        self.glyphs.clear();
        self.dirty = true;
    }
}
