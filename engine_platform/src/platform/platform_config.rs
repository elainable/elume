use engine_common::vector::Vec2;

/// 창을 띄울 때 한 번 쓰는 설정.
#[derive(Debug, Clone)]
pub struct PlatformConfig {
    pub title: String,
    /// 논리 픽셀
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
