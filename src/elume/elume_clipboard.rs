use mlua::{Lua, LuaString, Table};

use crate::elume::elume_state::{Shared, function};

pub fn module(lua: &Lua, state: &Shared) -> mlua::Result<Table> {
    let clipboard = lua.create_table()?;

    clipboard.set(
        "get",
        function(lua, state, |s, ()| Ok(s.clipboard()?.get_text().ok()))?,
    )?;
    clipboard.set(
        "set",
        function(lua, state, |s, text: LuaString| {
            s.clipboard()?
                .set_text(text.to_str()?.to_string())
                .map_err(mlua::Error::external)
        })?,
    )?;

    Ok(clipboard)
}
