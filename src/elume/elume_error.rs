use std::fmt;
use std::path::PathBuf;

use engine_render::gpu::gpu_error::GpuError;

pub enum ElumeError {
    NotFound(PathBuf),
    Config(&'static str, &'static str),
    Lua(mlua::Error),
    Gpu(GpuError),
}

impl fmt::Display for ElumeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(path) => write!(f, "cannot find {}", path.display()),
            Self::Config(key, expected) => {
                write!(f, ".config.luau: elume.{key} must be {expected}")
            }
            Self::Lua(e) => write!(f, "{e}"),
            Self::Gpu(e) => write!(f, "{e}"),
        }
    }
}

impl From<mlua::Error> for ElumeError {
    fn from(e: mlua::Error) -> Self {
        Self::Lua(e)
    }
}

impl From<GpuError> for ElumeError {
    fn from(e: GpuError) -> Self {
        Self::Gpu(e)
    }
}
