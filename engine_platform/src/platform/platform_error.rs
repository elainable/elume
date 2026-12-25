use std::fmt;

use winit::error::{EventLoopError, OsError};

/// 이벤트 루프나 창을 만들지 못함. `Display`로 메시지를 낼 수 있다.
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
