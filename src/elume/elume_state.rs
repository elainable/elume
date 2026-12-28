use std::cell::RefCell;
use std::mem;
use std::path::PathBuf;
use std::rc::Rc;

use arboard::Clipboard;
use mlua::{FromLuaMulti, Function, IntoLuaMulti, Lua};

use engine_common::color::Color;
use engine_platform::platform::Platform;
use engine_platform::platform::platform_input::PlatformInput;
use engine_platform::platform::platform_time::PlatformTime;
use engine_platform::platform::platform_window::PlatformWindow;
use engine_render::draw::DrawList;
use engine_render::draw::draw_transform::Transform;
use engine_render::font::Font;
use engine_render::gpu::gpu_error::GpuError;
use engine_render::renderer::Renderer;

pub type Shared = Rc<RefCell<ElumeState>>;

#[derive(Default)]
pub struct ElumeState {
    pub draw_list: DrawList,
    pub color: Color,
    pub input: PlatformInput,
    pub time: PlatformTime,
    pub window: Option<PlatformWindow>,
    pub renderer: Option<Renderer>,
    pub fonts: Vec<Font>,
    pub transforms: Vec<Transform>,
    pub root: PathBuf,
    pub exit: bool,
    pub clipboard: Option<Clipboard>,
}

impl ElumeState {
    pub fn lend(&mut self, platform: &mut Platform) {
        self.draw_list.clear();
        self.transforms.clear();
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

    pub fn renderer(&mut self) -> mlua::Result<&mut Renderer> {
        self.renderer
            .as_mut()
            .ok_or_else(|| mlua::Error::runtime("renderer is not ready"))
    }

    pub fn render(&mut self) -> Result<(), GpuError> {
        let Some(renderer) = &mut self.renderer else {
            return Ok(());
        };

        for font in &mut self.fonts {
            renderer.update_font(font);
        }

        renderer.render(&self.draw_list)
    }

    /// Kept open, since on Linux copied text lives only as long as it does.
    pub fn clipboard(&mut self) -> mlua::Result<&mut Clipboard> {
        if self.clipboard.is_none() {
            self.clipboard =
                Some(Clipboard::new().map_err(mlua::Error::external)?);
        }

        Ok(self.clipboard.as_mut().expect("opened above"))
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
