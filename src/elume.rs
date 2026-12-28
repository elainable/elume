use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use mlua::thread::ThreadStatus;
use mlua::{Function, Lua, Table, Thread};

use engine_platform::platform::{App, Platform};
use engine_render::renderer::Renderer;

use crate::elume::elume_config::ElumeConfig;
use crate::elume::elume_error::ElumeError;
use crate::elume::elume_require::ElumeRequire;
use crate::elume::elume_scheduler::ElumeScheduler;
use crate::elume::elume_state::{ElumeState, Shared};

mod elume_clipboard;
mod elume_config;
mod elume_error;
mod elume_gfx;
mod elume_input;
mod elume_require;
mod elume_scheduler;
mod elume_state;
mod elume_time;
mod elume_window;

pub struct Elume {
    pub config: ElumeConfig,
    pub error: Option<ElumeError>,
    _lua: Lua,
    scheduler: ElumeScheduler,
    main: Thread,
    state: Shared,
}

impl Elume {
    pub fn new(path: &Path) -> Result<Self, ElumeError> {
        let lua = Lua::new();
        let config = ElumeConfig::load(&lua, path)?;
        let state = Rc::new(RefCell::new(ElumeState {
            root: config.root.clone(),
            ..Default::default()
        }));
        let scheduler = ElumeScheduler::new(&lua)?;
        let require = ElumeRequire::new(modules(&lua, &state, &scheduler)?);

        lua.globals()
            .set("require", lua.create_require_function(require)?)?;

        let main = scheduler.main(entry(&lua, &config.main)?)?;

        Ok(Self {
            config,
            error: None,
            _lua: lua,
            scheduler,
            main,
            state,
        })
    }

    fn step(&mut self, platform: &mut Platform) -> Result<(), ElumeError> {
        self.state.borrow_mut().lend(platform);

        let result = self
            .scheduler
            .step(platform.time.delta, platform.time.elapsed);

        self.state.borrow_mut().give_back(platform);
        result?;

        if self.main.status() != ThreadStatus::Resumable {
            platform.exit();
        }

        self.state.borrow_mut().render()?;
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

        platform.time.step = self.config.step;

        match pollster::block_on(Renderer::new(platform.window.handle())) {
            Ok(mut renderer) => {
                renderer.set_vsync(self.config.vsync);
                self.state.borrow_mut().renderer = Some(renderer);
            }
            Err(e) => self.fail(platform, e.into()),
        }
    }

    fn resize(&mut self, width: u32, height: u32) {
        if let Some(renderer) = &mut self.state.borrow_mut().renderer {
            renderer.resize(width, height);
        }
    }

    fn frame(&mut self, platform: &mut Platform) {
        if let Err(e) = self.step(platform) {
            self.fail(platform, e);
        }
    }
}

fn entry(lua: &Lua, file: &Path) -> Result<Function, ElumeError> {
    if !file.is_file() {
        return Err(ElumeError::NotFound(file.to_path_buf()));
    }

    Ok(lua.load(file).into_function()?)
}

fn modules(
    lua: &Lua,
    state: &Shared,
    scheduler: &ElumeScheduler,
) -> mlua::Result<Table> {
    let modules = lua.create_table()?;

    modules.set("clipboard", elume_clipboard::module(lua, state)?)?;
    modules.set("gfx", elume_gfx::module(lua, state)?)?;
    modules.set("input", elume_input::module(lua, state)?)?;
    modules.set("task", scheduler.task.clone())?;
    modules.set(
        "time",
        elume_time::module(lua, state, scheduler.frame.clone())?,
    )?;
    modules.set("window", elume_window::module(lua, state)?)?;

    Ok(modules)
}
