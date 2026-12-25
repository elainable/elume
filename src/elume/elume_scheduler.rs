use mlua::{Function, Lua, Table, Thread};

const SOURCE: &str = include_str!("elume_scheduler.luau");

pub struct ElumeScheduler {
    pub task: Table,
    pub frame: Function,
    step: Function,
    main: Function,
}

impl ElumeScheduler {
    pub fn new(lua: &Lua) -> mlua::Result<Self> {
        let scheduler: Table =
            lua.load(SOURCE).set_name("=elume_scheduler").eval()?;

        Ok(Self {
            task: scheduler.get("task")?,
            frame: scheduler.get("frame")?,
            step: scheduler.get("step")?,
            main: scheduler.get("main")?,
        })
    }

    pub fn main(&self, entry: Function) -> mlua::Result<Thread> {
        self.main.call(entry)
    }

    pub fn step(&self, delta: f32, elapsed: f64) -> mlua::Result<()> {
        match self.step.call::<Option<String>>((delta, elapsed))? {
            Some(error) => Err(mlua::Error::runtime(error)),
            None => Ok(()),
        }
    }
}
