use mlua::UserData;

#[derive(Debug, Clone, Copy)]
pub struct GfxFont(pub usize);

impl UserData for GfxFont {}
