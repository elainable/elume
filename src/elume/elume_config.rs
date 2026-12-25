use std::path::{Path, PathBuf};

use mlua::{Lua, Table};

use engine_common::vector::Vec2;
use engine_platform::platform::platform_config::PlatformConfig;

use crate::elume::elume_error::ElumeError;

pub struct ElumeConfig {
    pub title: String,
    pub size: Vec2,
    pub resizable: bool,
    pub vsync: bool,
    pub step: f32,
    pub main: PathBuf,
    pub root: PathBuf,
}

impl ElumeConfig {
    pub fn load(lua: &Lua, path: &Path) -> Result<Self, ElumeError> {
        if !path.is_dir() {
            let root = path.parent().unwrap_or(Path::new(".")).to_path_buf();

            return Ok(Self::new(path.to_path_buf(), root));
        }

        let mut config = Self::new(path.join("main.luau"), path.to_path_buf());
        let file = path.join(".config.luau");

        if !file.is_file() {
            return Ok(config);
        }

        let root: Table = lua.load(file.as_path()).eval()?;
        let Some(elume) = root.get::<Option<Table>>("elume")? else {
            return Ok(config);
        };

        if let Some(title) = elume.get("title")? {
            config.title = title;
        }

        if let Some(size) = elume.get::<Option<Vec<f32>>>("size")? {
            config.size = match size[..] {
                [w, h] => Vec2::new(w, h),
                _ => {
                    return Err(ElumeError::Config(
                        "size",
                        "{ width, height }",
                    ));
                }
            };
        }

        if let Some(resizable) = elume.get("resizable")? {
            config.resizable = resizable;
        }

        if let Some(vsync) = elume.get("vsync")? {
            config.vsync = vsync;
        }

        if let Some(step) = elume.get("step")? {
            config.step = step;
        }

        if let Some(main) = elume.get::<Option<String>>("main")? {
            config.main = path.join(main);
        }

        Ok(config)
    }

    pub fn platform(&self) -> PlatformConfig {
        PlatformConfig {
            title: self.title.clone(),
            size: self.size,
            resizable: self.resizable,
        }
    }

    fn new(main: PathBuf, root: PathBuf) -> Self {
        let platform = PlatformConfig::default();

        Self {
            title: platform.title,
            size: platform.size,
            resizable: platform.resizable,
            vsync: true,
            step: 1.0 / 60.0,
            main,
            root,
        }
    }
}
