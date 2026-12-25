use std::io;

use mlua::luau::{FsRequirer, NavigateError, Require};
use mlua::{Function, Lua, Table, Value};

pub struct ElumeRequire {
    fs: FsRequirer,
    modules: Table,
    module: Option<String>,
}

impl ElumeRequire {
    pub fn new(modules: Table) -> Self {
        Self {
            fs: FsRequirer::new(),
            modules,
            module: None,
        }
    }
}

impl Require for ElumeRequire {
    fn is_require_allowed(&self, chunk_name: &str) -> bool {
        self.fs.is_require_allowed(chunk_name)
    }

    fn reset(&mut self, chunk_name: &str) -> Result<(), NavigateError> {
        self.module = None;
        self.fs.reset(chunk_name)
    }

    fn jump_to_alias(&mut self, path: &str) -> Result<(), NavigateError> {
        self.module = None;
        self.fs.jump_to_alias(path)
    }

    fn to_alias_override(&mut self, alias: &str) -> Result<(), NavigateError> {
        if alias != "elume" {
            return Err(NavigateError::NotFound);
        }

        self.module = Some(String::new());
        Ok(())
    }

    fn to_parent(&mut self) -> Result<(), NavigateError> {
        match self.module {
            Some(_) => Err(NavigateError::NotFound),
            None => self.fs.to_parent(),
        }
    }

    fn to_child(&mut self, name: &str) -> Result<(), NavigateError> {
        match self.module.as_deref() {
            None => self.fs.to_child(name),
            Some("") if self.modules.contains_key(name).unwrap_or(false) => {
                self.module = Some(name.to_string());
                Ok(())
            }
            Some(_) => Err(NavigateError::NotFound),
        }
    }

    fn has_module(&self) -> bool {
        self.module.is_some() || self.fs.has_module()
    }

    fn cache_key(&self) -> String {
        match self.module.as_deref() {
            None => self.fs.cache_key(),
            Some("") => "@elume".to_string(),
            Some(module) => format!("@elume/{module}"),
        }
    }

    fn has_config(&self) -> bool {
        self.module.is_none() && self.fs.has_config()
    }

    fn config(&self) -> io::Result<Vec<u8>> {
        self.fs.config()
    }

    fn loader(&self, lua: &Lua) -> mlua::Result<Function> {
        let value = match self.module.as_deref() {
            None => return self.fs.loader(lua),
            Some("") => Value::Table(self.modules.clone()),
            Some(module) => self.modules.get(module)?,
        };

        lua.create_function(move |_, ()| Ok(value.clone()))
    }
}
