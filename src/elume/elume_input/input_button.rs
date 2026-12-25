use mlua::LuaString;

use engine_platform::platform::platform_input::MouseButton;

pub fn button(name: &LuaString) -> mlua::Result<MouseButton> {
    match &*name.to_str()? {
        "left" => Ok(MouseButton::Left),
        "right" => Ok(MouseButton::Right),
        "middle" => Ok(MouseButton::Middle),
        "back" => Ok(MouseButton::Back),
        "forward" => Ok(MouseButton::Forward),
        name => Err(mlua::Error::runtime(format!("unknown button '{name}'"))),
    }
}
