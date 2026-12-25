use std::time::{Duration, Instant};

const MAX_DELTA: f32 = 0.25;
const MAX_STEPS: u32 = 8;

/// 프레임 시간과 고정 간격 업데이트.
///
/// 고정 간격 로직은 매 프레임 `steps`번 `step`만큼 돌리고,
/// 그리기는 `alpha`로 이전과 다음 상태 사이를 보간한다.
#[derive(Debug, Clone, Copy)]
pub struct PlatformTime {
    /// 지난 프레임부터, 초, 최대 0.25
    pub delta: f32,
    /// 시작부터, 초
    pub elapsed: f64,
    /// 고정 간격, 초
    pub step: f32,
    pub steps: u32,
    /// 0..1
    pub alpha: f32,
    /// 초당 프레임 상한, `None`이면 vsync에 맡긴다
    pub limit: Option<f32>,
    start: Instant,
    last: Instant,
    accumulator: f32,
}

impl PlatformTime {
    pub(crate) fn new() -> Self {
        let now = Instant::now();

        Self {
            delta: 0.0,
            elapsed: 0.0,
            step: 1.0 / 60.0,
            steps: 0,
            alpha: 0.0,
            limit: None,
            start: now,
            last: now,
            accumulator: 0.0,
        }
    }

    pub(crate) fn restart(&mut self) {
        let now = Instant::now();

        self.start = now;
        self.last = now;
        self.accumulator = 0.0;
    }

    pub(crate) fn tick(&mut self) {
        let now = Instant::now();

        self.delta = (now - self.last).as_secs_f32().min(MAX_DELTA);
        self.elapsed = (now - self.start).as_secs_f64();
        self.last = now;
        self.accumulator += self.delta;
        self.steps = 0;

        while self.accumulator >= self.step && self.steps < MAX_STEPS {
            self.accumulator -= self.step;
            self.steps += 1;
        }

        if self.steps == MAX_STEPS {
            self.accumulator = 0.0;
        }

        self.alpha = self.accumulator / self.step;
    }

    pub(crate) fn next_frame(&self) -> Option<Instant> {
        let limit = self.limit.filter(|fps| *fps > 0.0)?;

        Some(self.last + Duration::from_secs_f32(1.0 / limit))
    }
}

impl Default for PlatformTime {
    fn default() -> Self {
        Self::new()
    }
}
