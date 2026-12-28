//! Runs the renderer alone: a scratch scene of shapes and a sprite.
//! The circle follows the mouse. F toggles fullscreen, V vsync, C the cursor, Esc quits.

use engine_common::color::Color;
use engine_common::vector::Vec2;
use engine_platform::platform::platform_config::PlatformConfig;
use engine_platform::platform::platform_input::Key;
use engine_platform::platform::{self, App, Platform};
use engine_render::draw::DrawList;
use engine_render::draw::draw_circle::Circle;
use engine_render::draw::draw_clip::Clip;
use engine_render::draw::draw_line::Line;
use engine_render::draw::draw_rect::Rect;
use engine_render::draw::draw_sprite::Sprite;
use engine_render::renderer::Renderer;
use engine_render::texture::TextureId;

struct Preview {
    renderer: Option<Renderer>,
    draw_list: DrawList,
    vsync: bool,
    cursor: bool,
    checker: Option<TextureId>,
}

impl Preview {
    fn new() -> Self {
        Self {
            renderer: None,
            draw_list: DrawList::new(),
            vsync: true,
            cursor: true,
            checker: None,
        }
    }
}

impl App for Preview {
    fn start(&mut self, platform: &mut Platform) {
        let window = platform.window.handle();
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

    fn frame(&mut self, platform: &mut Platform) {
        if platform.input.pressed(Key::Escape) {
            platform.exit();
        }

        if platform.input.pressed(Key::KeyF) {
            let fullscreen = platform.window.fullscreen();

            platform.window.set_fullscreen(!fullscreen);
        }

        if platform.input.pressed(Key::KeyV)
            && let Some(renderer) = &mut self.renderer
        {
            self.vsync = !self.vsync;
            renderer.set_vsync(self.vsync);
        }

        if platform.input.pressed(Key::KeyC) {
            self.cursor = !self.cursor;
            platform.window.set_cursor_visible(self.cursor);
        }

        if platform.input.pressed(Key::KeyV)
            || platform.input.pressed(Key::KeyC)
        {
            platform.window.set_title(&format!(
                "engine-render  vsync: {}  cursor: {}",
                self.vsync, self.cursor
            ));
        }

        self.scene(platform);

        if let Some(renderer) = &mut self.renderer
            && let Err(e) = renderer.render(&self.draw_list)
        {
            eprintln!("{e}");
        }
    }
}

impl Preview {
    fn scene(&mut self, platform: &Platform) {
        let time = platform.time.elapsed as f32;
        let list = &mut self.draw_list;

        list.clear();
        list.background = Color::rgb(0.1, 0.1, 0.12);
        list.push(Rect {
            position: Vec2::new(100.0, 100.0),
            size: Vec2::new(200.0, 120.0),
            color: Color::rgb(0.9, 0.3, 0.4),
            radius: 24.0,
            ..Default::default()
        });
        list.push(Rect {
            position: Vec2::new(200.0 + time.sin() * 150.0, 300.0),
            size: Vec2::new(80.0, 80.0),
            color: Color::rgba(0.3, 0.7, 1.0, 0.8),
            ..Default::default()
        });
        list.push(Line {
            start: Vec2::new(100.0, 450.0),
            end: Vec2::new(300.0, 400.0 + time.cos() * 50.0),
            thickness: 4.0,
            color: Color::WHITE,
        });
        list.clip = Some(Clip {
            position: Vec2::new(600.0, 300.0),
            size: Vec2::new(200.0, 150.0),
            ..Default::default()
        });
        list.push(Rect {
            position: Vec2::new(600.0, 300.0),
            size: Vec2::new(200.0, 150.0),
            color: Color::rgb(0.2, 0.2, 0.25),
            ..Default::default()
        });
        list.push(Circle {
            center: Vec2::new(700.0 + time.sin() * 120.0, 375.0),
            radius: 50.0,
            color: Color::rgb(1.0, 0.8, 0.3),
        });
        list.clip = None;
        list.push(Circle {
            center: platform.input.mouse,
            radius: 60.0,
            color: Color::rgb(0.4, 0.9, 0.5),
        });

        if let Some(checker) = self.checker {
            list.push(Sprite {
                rotation: time,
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
    let config = PlatformConfig {
        title: "engine-render".to_string(),
        ..Default::default()
    };

    if let Err(e) = platform::run(config, Preview::new()) {
        eprintln!("{e}");
    }
}
