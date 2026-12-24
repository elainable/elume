//! wgpu 렌더러: 그리기 목록을 받아 스프라이트, 도형, 텍스트를 그린다.
//! winit 창을 받아 그 위에 그린다.
//!
//! 좌표는 왼쪽 위가 (0, 0)이고 아래로 y가 커지는 논리 픽셀, 색은 sRGB다.
//!
//! ```no_run
//! use std::sync::Arc;
//!
//! use engine_common::color::Color;
//! use engine_common::vector::Vec2;
//! use engine_render::draw::DrawList;
//! use engine_render::draw::draw_circle::Circle;
//! use engine_render::gpu::gpu_error::GpuError;
//! use engine_render::renderer::Renderer;
//! use winit::window::Window;
//!
//! async fn draw(window: Arc<Window>) -> Result<(), GpuError> {
//!     let mut renderer = Renderer::new(window).await?;
//!     let mut list = DrawList::new();
//!
//!     list.push(Circle {
//!         center: Vec2::new(100.0, 100.0),
//!         radius: 20.0,
//!         color: Color::WHITE,
//!     });
//!
//!     renderer.render(&list)
//! }
//! ```
//!
//! 전체 예제는 `src/main.rs`.

pub mod draw;
pub mod gpu;
pub mod renderer;
pub mod texture;
