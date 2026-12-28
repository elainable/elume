use mlua::{Lua, LuaString, Table};

use engine_common::vector::Vec2;

use crate::elume::elume_input::input_button::button;
use crate::elume::elume_input::input_key::key;
use crate::elume::elume_state::{Shared, function};

mod input_button;
mod input_key;

type Name = LuaString;
type ImeArgs = (Option<f32>, Option<f32>, Option<f32>, Option<f32>);

pub fn module(lua: &Lua, state: &Shared) -> mlua::Result<Table> {
    let input = lua.create_table()?;

    input.set(
        "down",
        function(lua, state, |s, name: Name| Ok(s.input.down(key(&name)?)))?,
    )?;
    input.set(
        "pressed",
        function(lua, state, |s, name: Name| Ok(s.input.pressed(key(&name)?)))?,
    )?;
    input.set(
        "repeated",
        function(lua, state, |s, name: Name| {
            Ok(s.input.repeated(key(&name)?))
        })?,
    )?;
    input.set(
        "released",
        function(lua, state, |s, name: Name| {
            Ok(s.input.released(key(&name)?))
        })?,
    )?;
    input.set(
        "mouse_down",
        function(lua, state, |s, name: Name| {
            Ok(s.input.button_down(button(&name)?))
        })?,
    )?;
    input.set(
        "mouse_pressed",
        function(lua, state, |s, name: Name| {
            Ok(s.input.button_pressed(button(&name)?))
        })?,
    )?;
    input.set(
        "mouse_released",
        function(lua, state, |s, name: Name| {
            Ok(s.input.button_released(button(&name)?))
        })?,
    )?;
    input.set(
        "mouse",
        function(lua, state, |s, ()| Ok((s.input.mouse.x, s.input.mouse.y)))?,
    )?;
    input.set(
        "wheel",
        function(lua, state, |s, ()| Ok((s.input.wheel.x, s.input.wheel.y)))?,
    )?;
    input.set(
        "text",
        function(lua, state, |s, ()| Ok(s.input.text.clone()))?,
    )?;
    input.set(
        "composition",
        function(lua, state, |s, ()| Ok(s.input.composition.clone()))?,
    )?;
    input.set(
        "ime",
        function(lua, state, |s, (x, y, w, h): ImeArgs| {
            let area = match (x, y) {
                (Some(x), Some(y)) => Some((
                    Vec2::new(x, y),
                    Vec2::new(w.unwrap_or(0.0), h.unwrap_or(0.0)),
                )),
                _ => None,
            };

            if area.is_none() {
                s.input.composition.clear();
            }
            s.window()?.set_ime(area);
            Ok(())
        })?,
    )?;

    Ok(input)
}
