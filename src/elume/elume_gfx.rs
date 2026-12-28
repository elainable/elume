use std::fs;

use mlua::{Lua, Table, UserDataRef};

use engine_common::color::Color;
use engine_common::vector::Vec2;
use engine_render::draw::draw_circle::Circle;
use engine_render::draw::draw_clip::Clip;
use engine_render::draw::draw_gradient::Gradient;
use engine_render::draw::draw_line::Line;
use engine_render::draw::draw_rect::Rect;
use engine_render::draw::draw_sprite::Sprite;

use crate::elume::elume_gfx::gfx_font::GfxFont;
use crate::elume::elume_gfx::gfx_image::GfxImage;
use crate::elume::elume_state::{Shared, function};

mod gfx_font;
mod gfx_image;
mod gfx_system_font;

type Rgba = (f32, f32, f32, Option<f32>);
type RectArgs = (f32, f32, f32, f32, Option<f32>, Option<f32>, Option<f32>);
type TextArgs = (UserDataRef<GfxFont>, String, f32, f32, f32);
type MeasureArgs = (UserDataRef<GfxFont>, String, f32);
type RegionArgs = (UserDataRef<GfxImage>, f32, f32, f32, f32);
type SpriteArgs = (
    UserDataRef<GfxImage>,
    f32,
    f32,
    Option<f32>,
    Option<f32>,
    Option<f32>,
    Option<f32>,
);
type GradientArgs = (
    Option<f32>,
    Option<f32>,
    Option<f32>,
    Option<f32>,
    Option<f32>,
    Option<f32>,
    Option<f32>,
);
type ClipArgs = (Option<f32>, Option<f32>, Option<f32>, Option<f32>);

pub fn module(lua: &Lua, state: &Shared) -> mlua::Result<Table> {
    let gfx = lua.create_table()?;

    gfx.set(
        "background",
        function(lua, state, |s, (r, g, b): (f32, f32, f32)| {
            s.draw_list.background = Color::rgb(r, g, b);
            Ok(())
        })?,
    )?;
    gfx.set(
        "color",
        function(lua, state, |s, (r, g, b, a): Rgba| {
            s.color = Color::rgba(r, g, b, a.unwrap_or(1.0));
            Ok(())
        })?,
    )?;
    gfx.set(
        "gradient",
        function(lua, state, |s, args: GradientArgs| {
            let (r, g, b, a, rotation, x, y) = args;

            s.draw_list.gradient = match (r, g, b) {
                (Some(r), Some(g), Some(b)) => Some(Gradient {
                    color: Color::rgba(r, g, b, a.unwrap_or(1.0)),
                    rotation: rotation.unwrap_or(0.0),
                    offset: Vec2::new(x.unwrap_or(0.0), y.unwrap_or(0.0)),
                }),
                (None, None, None) => None,
                _ => {
                    return Err(mlua::Error::runtime(
                        "gfx.gradient takes r, g and b, or nothing",
                    ));
                }
            };
            Ok(())
        })?,
    )?;
    gfx.set(
        "layer",
        function(lua, state, |s, layer: i32| {
            s.draw_list.layer = layer;
            Ok(())
        })?,
    )?;
    gfx.set(
        "clip",
        function(lua, state, |s, args: ClipArgs| {
            s.draw_list.clip = match args {
                (Some(x), Some(y), Some(w), Some(h)) => {
                    Some(s.draw_list.transform.clip(Clip {
                        position: Vec2::new(x, y),
                        size: Vec2::new(w, h),
                        rotation: 0.0,
                    }))
                }
                (None, None, None, None) => None,
                _ => {
                    return Err(mlua::Error::runtime(
                        "gfx.clip takes x, y, w and h, or nothing",
                    ));
                }
            };
            Ok(())
        })?,
    )?;
    gfx.set(
        "push",
        function(lua, state, |s, ()| {
            s.transforms.push(s.draw_list.transform);
            Ok(())
        })?,
    )?;
    gfx.set(
        "pop",
        function(lua, state, |s, ()| {
            s.draw_list.transform = s.transforms.pop().ok_or_else(|| {
                mlua::Error::runtime("gfx.pop without a gfx.push")
            })?;
            Ok(())
        })?,
    )?;
    gfx.set(
        "translate",
        function(lua, state, |s, (x, y): (f32, f32)| {
            s.draw_list.transform =
                s.draw_list.transform.translate(Vec2::new(x, y));
            Ok(())
        })?,
    )?;
    gfx.set(
        "rotate",
        function(lua, state, |s, angle: f32| {
            s.draw_list.transform = s.draw_list.transform.rotate(angle);
            Ok(())
        })?,
    )?;
    gfx.set(
        "scale",
        function(lua, state, |s, factor: f32| {
            s.draw_list.transform = s.draw_list.transform.scale(factor);
            Ok(())
        })?,
    )?;
    gfx.set(
        "rect",
        function(
            lua,
            state,
            |s, (x, y, w, h, rotation, radius, stroke): RectArgs| {
                let color = s.color;

                s.draw_list.push(Rect {
                    position: Vec2::new(x, y),
                    size: Vec2::new(w, h),
                    rotation: rotation.unwrap_or(0.0),
                    color,
                    radius: radius.unwrap_or(0.0),
                    stroke: stroke.unwrap_or(0.0),
                });
                Ok(())
            },
        )?,
    )?;
    gfx.set(
        "circle",
        function(lua, state, |s, (x, y, radius): (f32, f32, f32)| {
            let color = s.color;

            s.draw_list.push(Circle {
                center: Vec2::new(x, y),
                radius,
                color,
            });
            Ok(())
        })?,
    )?;
    gfx.set(
        "line",
        function(lua, state, |s, (x1, y1, x2, y2, thickness): (f32, f32, f32, f32, Option<f32>)| {
            let color = s.color;

            s.draw_list.push(Line {
                start: Vec2::new(x1, y1),
                end: Vec2::new(x2, y2),
                thickness: thickness.unwrap_or(1.0),
                color,
            });
            Ok(())
        })?,
    )?;

    gfx.set(
        "font",
        function(lua, state, |s, path: Option<String>| {
            let bytes = match &path {
                Some(path) => fs::read(s.root.join(path)).map_err(|e| {
                    mlua::Error::runtime(format!("cannot read {path}: {e}"))
                })?,
                None => gfx_system_font::read().ok_or_else(|| {
                    mlua::Error::runtime("no system font found, pass a path")
                })?,
            };
            let name = path.as_deref().unwrap_or("the system font");
            let font = s.renderer()?.font(&bytes).ok_or_else(|| {
                mlua::Error::runtime(format!("{name} is not a font"))
            })?;

            s.fonts.push(font);
            Ok(GfxFont(s.fonts.len() - 1))
        })?,
    )?;
    gfx.set(
        "text",
        function(lua, state, |s, (font, text, x, y, size): TextArgs| {
            let zoom = s.draw_list.transform.scale.abs();

            if zoom == 0.0 {
                return Ok(());
            }

            let scale = s.window()?.scale() as f32 * zoom;
            let color = s.color;
            let text = s.fonts[font.0].text(
                &text,
                Vec2::new(x, y),
                size,
                scale,
                color,
            );

            s.draw_list.push(text);
            Ok(())
        })?,
    )?;
    gfx.set(
        "measure",
        function(lua, state, |s, (font, text, size): MeasureArgs| {
            let size = s.fonts[font.0].measure(&text, size);

            Ok((size.x, size.y))
        })?,
    )?;

    gfx.set(
        "image",
        function(lua, state, |s, path: String| {
            let file = s.root.join(&path);
            let bytes = fs::read(&file).map_err(|e| {
                mlua::Error::runtime(format!("cannot read {path}: {e}"))
            })?;
            let pixels = image::load_from_memory(&bytes)
                .map_err(|e| {
                    mlua::Error::runtime(format!("cannot decode {path}: {e}"))
                })?
                .to_rgba8();
            let texture = s
                .renderer()?
                .texture(pixels.width(), pixels.height(), &pixels)
                .ok_or_else(|| {
                    mlua::Error::runtime(format!("{path} has no pixels"))
                })?;

            Ok(GfxImage {
                texture,
                region: None,
            })
        })?,
    )?;
    gfx.set(
        "region",
        lua.create_function(|_, (image, x, y, w, h): RegionArgs| {
            Ok(image.region(Vec2::new(x, y), Vec2::new(w, h)))
        })?,
    )?;
    gfx.set(
        "sprite",
        function(lua, state, |s, args: SpriteArgs| {
            let (image, x, y, w, h, rotation, radius) = args;
            let size = image.size();

            s.draw_list.push(Sprite {
                rotation: rotation.unwrap_or(0.0),
                color: s.color,
                region: image.region,
                radius: radius.unwrap_or(0.0),
                ..Sprite::new(
                    image.texture,
                    Vec2::new(x, y),
                    Vec2::new(w.unwrap_or(size.x), h.unwrap_or(size.y)),
                )
            });
            Ok(())
        })?,
    )?;

    Ok(gfx)
}
