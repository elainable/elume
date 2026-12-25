use std::fmt;

use wgpu::{CreateSurfaceError, RequestAdapterError, RequestDeviceError};

/// Failed to connect the GPU or get a frame. Implements `Display`.
#[derive(Debug)]
pub enum GpuError {
    CreateSurface(CreateSurfaceError),
    RequestAdapter(RequestAdapterError),
    RequestDevice(RequestDeviceError),
    UnsupportedSurface,
    SurfaceLost,
    Validation,
}

impl fmt::Display for GpuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CreateSurface(e) => write!(f, "cannot create surface: {e}"),
            Self::RequestAdapter(e) => write!(f, "no GPU adapter: {e}"),
            Self::RequestDevice(e) => {
                write!(f, "cannot create GPU device: {e}")
            }
            Self::UnsupportedSurface => {
                write!(f, "adapter does not support the surface")
            }
            Self::SurfaceLost => write!(f, "surface lost"),
            Self::Validation => {
                write!(f, "validation error on getting a frame")
            }
        }
    }
}

impl std::error::Error for GpuError {}

impl From<CreateSurfaceError> for GpuError {
    fn from(e: CreateSurfaceError) -> Self {
        Self::CreateSurface(e)
    }
}

impl From<RequestAdapterError> for GpuError {
    fn from(e: RequestAdapterError) -> Self {
        Self::RequestAdapter(e)
    }
}

impl From<RequestDeviceError> for GpuError {
    fn from(e: RequestDeviceError) -> Self {
        Self::RequestDevice(e)
    }
}
