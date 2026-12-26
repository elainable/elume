use engine_common::color::Color;
use engine_common::vector::Vec2;

use crate::draw::draw_quad::Quad;
use crate::draw::draw_text::Text;
use crate::font::font_atlas::FontAtlas;
use crate::texture::TextureId;

pub(crate) mod font_atlas;
pub(crate) mod font_glyph;

/// A font and the glyphs it has rasterized. Made by [`Renderer::font`](crate::renderer::Renderer::font).
pub struct Font {
    face: fontdue::Font,
    pub(crate) atlas: FontAtlas,
}

impl Font {
    pub(crate) fn new(face: fontdue::Font, texture: TextureId) -> Self {
        Self {
            face,
            atlas: FontAtlas::new(texture),
        }
    }

    /// Lays out `text` from its top left. `\n` starts a new line.
    ///
    /// `size` is in logical pixels; `scale` is physical pixels per logical pixel, so glyphs stay sharp.
    pub fn text(
        &mut self,
        text: &str,
        position: Vec2,
        size: f32,
        scale: f32,
        color: Color,
    ) -> Text {
        let px = size * scale;
        let (ascent, line) = self.line(px);
        let origin = Vec2::new(
            (position.x * scale).round(),
            (position.y * scale).round(),
        );
        let atlas = self.atlas.texture;
        let color = color.linear();
        let mut quads = Vec::new();
        let mut pen = Vec2::new(0.0, ascent.round());
        let mut previous = None;

        for c in text.chars() {
            if c == '\n' {
                pen = Vec2::new(0.0, pen.y + line.round());
                previous = None;
                continue;
            }

            if let Some(previous) = previous {
                pen.x +=
                    self.face.horizontal_kern(previous, c, px).unwrap_or(0.0);
            }

            let glyph = self.atlas.glyph(&self.face, c, px);

            if glyph.size.x > 0.0 {
                let border = Vec2::new(1.0, 1.0);
                let corner = Vec2::new(
                    origin.x + pen.x.round() + glyph.offset.x,
                    origin.y + pen.y - glyph.offset.y,
                ) - border;
                let size = glyph.size + border * 2.0;

                quads.push(Quad {
                    color,
                    texture: Some(atlas),
                    uv_position: (glyph.atlas_position - border) / atlas.size,
                    uv_size: size / atlas.size,
                    ..Quad::new(corner * (1.0 / scale), size * (1.0 / scale))
                });
            }

            pen.x += glyph.advance;
            previous = Some(c);
        }

        Text::new(quads)
    }

    /// The size [`text`](Self::text) takes, logical pixels.
    pub fn measure(&self, text: &str, size: f32) -> Vec2 {
        let (_, line) = self.line(size);
        let mut width: f32 = 0.0;
        let mut lines = 0;

        for row in text.split('\n') {
            let mut x = 0.0;
            let mut previous = None;

            for c in row.chars() {
                if let Some(previous) = previous {
                    x += self
                        .face
                        .horizontal_kern(previous, c, size)
                        .unwrap_or(0.0);
                }

                x += self.face.metrics(c, size).advance_width;
                previous = Some(c);
            }

            width = width.max(x);
            lines += 1;
        }

        Vec2::new(width, line * lines as f32)
    }

    fn line(&self, px: f32) -> (f32, f32) {
        self.face
            .horizontal_line_metrics(px)
            .map_or((px, px * 1.2), |metrics| {
                (metrics.ascent, metrics.new_line_size)
            })
    }
}
