//! wgpu renderer: draws shapes, sprites and text from a draw list
//! onto a winit window.
//!
//! Coordinates are logical pixels, (0, 0) at the top left with y growing down. Colors are sRGB.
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
//! See `src/main.rs` for a full example.

pub mod draw;
pub mod font;
pub mod gpu;
pub mod renderer;
pub mod texture;
