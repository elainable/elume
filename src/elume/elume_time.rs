use mlua::{Function, Lua, Table};

use crate::elume::elume_state::{Shared, function};

pub fn module(lua: &Lua, state: &Shared) -> mlua::Result<Table> {
    let time = lua.create_table()?;
    let coroutine: Table = lua.globals().get("coroutine")?;

    time.set("frame", coroutine.get::<Function>("yield")?)?;
    time.set("delta", function(lua, state, |s, ()| Ok(s.time.delta))?)?;
    time.set("elapsed", function(lua, state, |s, ()| Ok(s.time.elapsed))?)?;
    time.set("step", function(lua, state, |s, ()| Ok(s.time.step))?)?;
    time.set("steps", function(lua, state, |s, ()| Ok(s.time.steps))?)?;
    time.set("alpha", function(lua, state, |s, ()| Ok(s.time.alpha))?)?;
    time.set(
        "set_step",
        function(lua, state, |s, step: f32| {
            s.time.step = step;
            Ok(())
        })?,
    )?;
    time.set(
        "set_limit",
        function(lua, state, |s, fps: Option<f32>| {
            s.time.limit = fps;
            Ok(())
        })?,
    )?;

    Ok(time)
}
