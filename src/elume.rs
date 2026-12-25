use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use mlua::thread::ThreadStatus;
use mlua::{Function, Lua, Table, Thread};

use engine_platform::platform::{App, Platform};
use engine_render::renderer::Renderer;

use crate::elume::elume_error::ElumeError;
use crate::elume::elume_require::ElumeRequire;
use crate::elume::elume_state::{ElumeState, Shared};

mod elume_error;
mod elume_gfx;
mod elume_input;
mod elume_require;
mod elume_state;
mod elume_time;
mod elume_window;

pub struct Elume {
    pub error: Option<ElumeError>,
    _lua: Lua,
    thread: Thread,
    state: Shared,
    renderer: Option<Renderer>,
}

impl Elume {
    pub fn new(path: &str) -> Result<Self, ElumeError> {
        let lua = Lua::new();
        let state = Rc::new(RefCell::new(ElumeState::default()));
        let require = ElumeRequire::new(modules(&lua, &state)?);

        lua.globals()
            .set("require", lua.create_require_function(require)?)?;

        let thread = lua.create_thread(entry(&lua, Path::new(path))?)?;

        Ok(Self {
            error: None,
            _lua: lua,
            thread,
            state,
            renderer: None,
        })
    }

    fn step(&mut self, platform: &mut Platform) -> Result<(), ElumeError> {
        self.state.borrow_mut().lend(platform);

        let result = self.thread.resume::<()>(platform.time.delta);

        self.state.borrow_mut().give_back(platform);
        result?;

        if self.thread.status() != ThreadStatus::Resumable {
            platform.exit();
        }

        if let Some(renderer) = &mut self.renderer {
            renderer.render(&self.state.borrow().draw_list)?;
        }

        Ok(())
    }

    fn fail(&mut self, platform: &mut Platform, error: ElumeError) {
        self.error = Some(error);
        platform.exit();
    }
}

impl App for Elume {
    fn start(&mut self, platform: &mut Platform) {
        self.state.borrow_mut().window = Some(platform.window.clone());

        match pollster::block_on(Renderer::new(platform.window.handle())) {
            Ok(renderer) => self.renderer = Some(renderer),
            Err(e) => self.fail(platform, e.into()),
        }
    }

    fn resize(&mut self, width: u32, height: u32) {
        if let Some(renderer) = &mut self.renderer {
            renderer.resize(width, height);
        }
    }

    fn frame(&mut self, platform: &mut Platform) {
        if let Err(e) = self.step(platform) {
            self.fail(platform, e);
        }
    }
}

fn entry(lua: &Lua, path: &Path) -> Result<Function, ElumeError> {
    let file = if path.is_dir() {
        path.join("init.luau")
    } else {
        path.to_path_buf()
    };

    if !file.is_file() {
        return Err(ElumeError::NotFound(file));
    }

    let main = lua
        .load(file.as_path())
        .set_name(format!("@{}", path.display()))
        .into_function()?;

    Ok(main)
}

fn modules(lua: &Lua, state: &Shared) -> mlua::Result<Table> {
    let modules = lua.create_table()?;

    modules.set("gfx", elume_gfx::module(lua, state)?)?;
    modules.set("input", elume_input::module(lua, state)?)?;
    modules.set("time", elume_time::module(lua, state)?)?;
    modules.set("window", elume_window::module(lua, state)?)?;

    Ok(modules)
}
