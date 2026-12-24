use engine_common::vector::Vec2;

use crate::texture::TextureId;

/// 그리기의 기본 단위: 화면의 사각형 하나와 그 안을 채우는 방법.
#[derive(Debug, Clone, Copy)]
pub struct Quad {
    /// 회전 전 왼쪽 위, 논리 픽셀
    pub position: Vec2,
    /// 논리 픽셀
    pub size: Vec2,
    /// 가운데를 축으로 시계 방향, 라디안
    pub rotation: f32,
    /// 선형 RGBA
    pub color: [f32; 4],
    pub texture: Option<TextureId>,
    /// 텍스처 안의 비율, 0..1
    pub uv_position: Vec2,
    /// 텍스처 안의 비율, 0..1
    pub uv_size: Vec2,
    pub shape: QuadShape,
}

/// quad 안을 채우는 모양.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuadShape {
    Rect = 0,
    Ellipse = 1,
}

impl Quad {
    pub fn new(position: Vec2, size: Vec2) -> Self {
        Self {
            position,
            size,
            rotation: 0.0,
            color: [1.0; 4],
            texture: None,
            uv_position: Vec2::new(0.0, 0.0),
            uv_size: Vec2::new(1.0, 1.0),
            shape: QuadShape::Rect,
        }
    }
}

/// [`DrawList::push`](crate::draw::DrawList::push)에 넣을 수 있는 것. 자기를 quad로 바꿔 `out`에 쌓는다.
pub trait QuadDraw {
    fn quads(&self, out: &mut Vec<Quad>);
}
