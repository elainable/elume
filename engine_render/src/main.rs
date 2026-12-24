//! render만 띄워 보는 실행 파일: 도형과 스프라이트를 그리는 임시 장면.

use std::sync::Arc;

use engine_common::color::Color;
use engine_common::vector::Vec2;
use engine_platform::platform::{self, App, Window};
use engine_render::draw::DrawList;
use engine_render::draw::draw_circle::Circle;
use engine_render::draw::draw_line::Line;
use engine_render::draw::draw_rect::Rect;
use engine_render::draw::draw_sprite::Sprite;
use engine_render::renderer::Renderer;
use engine_render::texture::TextureId;

struct Preview {
    renderer: Option<Renderer>,
    draw_list: DrawList,
    time: f32,
    checker: Option<TextureId>,
}

impl Preview {
    fn new() -> Self {
        Self {
            renderer: None,
            draw_list: DrawList::new(),
            time: 0.0,
            checker: None,
        }
    }
}

impl App for Preview {
    fn start(&mut self, window: Arc<Window>) {
        let mut renderer = match pollster::block_on(Renderer::new(window)) {
            Ok(renderer) => renderer,
            Err(e) => return eprintln!("{e}"),
        };

        self.checker = renderer.texture(8, 8, &checker(8));
        self.renderer = Some(renderer);
    }

    fn resize(&mut self, width: u32, height: u32) {
        if let Some(renderer) = &mut self.renderer {
            renderer.resize(width, height);
        }
    }

    fn frame(&mut self, dt: f32) {
        self.time += dt;
        self.scene();

        if let Some(renderer) = &mut self.renderer
            && let Err(e) = renderer.render(&self.draw_list)
        {
            eprintln!("{e}");
        }
    }
}

impl Preview {
    fn scene(&mut self) {
        let list = &mut self.draw_list;

        list.clear();
        list.background = Color::rgb(0.1, 0.1, 0.12);
        list.push(Rect {
            position: Vec2::new(100.0, 100.0),
            size: Vec2::new(200.0, 120.0),
            color: Color::rgb(0.9, 0.3, 0.4),
            ..Default::default()
        });
        list.push(Rect {
            position: Vec2::new(200.0 + self.time.sin() * 150.0, 300.0),
            size: Vec2::new(80.0, 80.0),
            color: Color::rgba(0.3, 0.7, 1.0, 0.8),
            ..Default::default()
        });
        list.push(Line {
            start: Vec2::new(100.0, 450.0),
            end: Vec2::new(300.0, 400.0 + self.time.cos() * 50.0),
            thickness: 4.0,
            color: Color::WHITE,
        });
        list.push(Circle {
            center: Vec2::new(500.0, 400.0),
            radius: 60.0,
            color: Color::rgb(0.4, 0.9, 0.5),
        });

        if let Some(checker) = self.checker {
            list.push(Sprite {
                rotation: self.time,
                ..Sprite::new(
                    checker,
                    Vec2::new(400.0, 80.0),
                    Vec2::new(160.0, 160.0),
                )
            });
        }
    }
}

fn checker(n: u32) -> Vec<u8> {
    let mut rgba = Vec::with_capacity((n * n * 4) as usize);

    for y in 0..n {
        for x in 0..n {
            let pixel = if (x + y) % 2 == 0 {
                [240, 200, 80, 255]
            } else {
                [60, 40, 90, 255]
            };

            rgba.extend_from_slice(&pixel);
        }
    }

    rgba
}

fn main() {
    if let Err(e) = platform::run("engine-render", Preview::new()) {
        eprintln!("{e}");
    }
}
