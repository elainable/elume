use std::f32::consts::PI;

use engine_common::vector::Vec2;

use crate::draw::draw_clip::Clip;
use crate::draw::draw_quad::Quad;

/// Moves, turns and scales the items pushed while it is set.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    /// Logical pixels
    pub translation: Vec2,
    /// Clockwise, radians
    pub rotation: f32,
    /// Same on both axes
    pub scale: f32,
}

impl Transform {
    pub const IDENTITY: Self = Self {
        translation: Vec2::new(0.0, 0.0),
        rotation: 0.0,
        scale: 1.0,
    };

    /// Moves by `offset` along this transform's own axes.
    pub fn translate(self, offset: Vec2) -> Self {
        Self {
            translation: self.point(offset),
            ..self
        }
    }

    /// Turns clockwise by `angle` radians.
    pub fn rotate(self, angle: f32) -> Self {
        Self {
            rotation: self.rotation + angle,
            ..self
        }
    }

    /// Scales by `factor`.
    pub fn scale(self, factor: f32) -> Self {
        Self {
            scale: self.scale * factor,
            ..self
        }
    }

    /// Where `point` lands on the screen.
    pub fn point(self, point: Vec2) -> Vec2 {
        let v = point * self.scale;
        let (sin, cos) = self.rotation.sin_cos();

        self.translation
            + Vec2::new(v.x * cos - v.y * sin, v.x * sin + v.y * cos)
    }

    /// Where `clip` lands on the screen.
    pub fn clip(self, clip: Clip) -> Clip {
        let center = self.point(clip.position + clip.size * 0.5);
        let size = clip.size * self.scale.abs();

        Clip {
            position: center - size * 0.5,
            size,
            rotation: clip.rotation + self.rotation,
        }
    }

    pub(crate) fn apply(self, quad: &mut Quad) {
        let center = self.point(quad.position + quad.size * 0.5);
        let flip = if self.scale < 0.0 { PI } else { 0.0 };

        quad.size = quad.size * self.scale.abs();
        quad.position = center - quad.size * 0.5;
        quad.rotation += self.rotation + flip;
        quad.radius *= self.scale.abs();
        quad.stroke *= self.scale.abs();
    }
}

impl Default for Transform {
    fn default() -> Self {
        Self::IDENTITY
    }
}
