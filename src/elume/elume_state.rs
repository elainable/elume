use std::cell::RefCell;
use std::mem;
use std::rc::Rc;

use mlua::{FromLuaMulti, Function, IntoLuaMulti, Lua};

use engine_common::color::Color;
use engine_platform::platform::Platform;
use engine_platform::platform::platform_input::PlatformInput;
use engine_platform::platform::platform_time::PlatformTime;
use engine_platform::platform::platform_window::PlatformWindow;
use engine_render::draw::DrawList;

pub type Shared = Rc<RefCell<ElumeState>>;

#[derive(Default)]
pub struct ElumeState {
    pub draw_list: DrawList,
    pub color: Color,
    pub input: PlatformInput,
    pub time: PlatformTime,
    pub window: Option<PlatformWindow>,
    pub exit: bool,
}

impl ElumeState {
    pub fn lend(&mut self, platform: &mut Platform) {
        self.draw_list.clear();
        self.input = mem::take(&mut platform.input);
        self.time = platform.time;
    }

    pub fn give_back(&mut self, platform: &mut Platform) {
        platform.input = mem::take(&mut self.input);
        platform.time = self.time;

        if self.exit {
            platform.exit();
        }
    }

    pub fn window(&self) -> mlua::Result<&PlatformWindow> {
        self.window
            .as_ref()
            .ok_or_else(|| mlua::Error::runtime("window is not open"))
    }
}

pub fn function<A, R>(
    lua: &Lua,
    state: &Shared,
    f: impl Fn(&mut ElumeState, A) -> mlua::Result<R> + 'static,
) -> mlua::Result<Function>
where
    A: FromLuaMulti,
    R: IntoLuaMulti,
{
    let state = state.clone();

    lua.create_function(move |_, args| f(&mut state.borrow_mut(), args))
}
