use mlua::{Lua, LuaString, Table};

use engine_common::vector::Vec2;

use crate::elume::elume_state::{Shared, function};

pub fn module(lua: &Lua, state: &Shared) -> mlua::Result<Table> {
    let window = lua.create_table()?;

    window.set(
        "set_title",
        function(lua, state, |s, title: LuaString| {
            s.window()?.set_title(&title.to_str()?);
            Ok(())
        })?,
    )?;
    window.set(
        "size",
        function(lua, state, |s, ()| {
            let size = s.window()?.size();

            Ok((size.x, size.y))
        })?,
    )?;
    window.set(
        "set_size",
        function(lua, state, |s, (w, h): (f32, f32)| {
            s.window()?.set_size(Vec2::new(w, h));
            Ok(())
        })?,
    )?;
    window.set(
        "scale",
        function(lua, state, |s, ()| Ok(s.window()?.scale()))?,
    )?;
    window.set(
        "fullscreen",
        function(lua, state, |s, ()| Ok(s.window()?.fullscreen()))?,
    )?;
    window.set(
        "set_fullscreen",
        function(lua, state, |s, fullscreen: bool| {
            s.window()?.set_fullscreen(fullscreen);
            Ok(())
        })?,
    )?;
    window.set(
        "set_cursor_visible",
        function(lua, state, |s, visible: bool| {
            s.window()?.set_cursor_visible(visible);
            Ok(())
        })?,
    )?;
    window.set(
        "close",
        function(lua, state, |s, ()| {
            s.exit = true;
            Ok(())
        })?,
    )?;

    Ok(window)
}
