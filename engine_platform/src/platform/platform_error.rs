use std::fmt;

use winit::error::{EventLoopError, OsError};

/// Failed to create the event loop or the window. Implements `Display`.
#[derive(Debug)]
pub enum PlatformError {
    EventLoop(EventLoopError),
    CreateWindow(OsError),
}

impl fmt::Display for PlatformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EventLoop(e) => write!(f, "event loop failed: {e}"),
            Self::CreateWindow(e) => write!(f, "cannot create window: {e}"),
        }
    }
}

impl std::error::Error for PlatformError {}

impl From<EventLoopError> for PlatformError {
    fn from(e: EventLoopError) -> Self {
        Self::EventLoop(e)
    }
}
