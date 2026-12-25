use engine_common::vector::Vec2;

/// Settings used once when the window opens.
#[derive(Debug, Clone)]
pub struct PlatformConfig {
    pub title: String,
    /// Logical pixels
    pub size: Vec2,
    pub resizable: bool,
}

impl Default for PlatformConfig {
    fn default() -> Self {
        Self {
            title: "elume".to_string(),
            size: Vec2::new(1280.0, 720.0),
            resizable: true,
        }
    }
}
