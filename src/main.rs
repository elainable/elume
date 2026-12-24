//! elume: Luau 런타임. `elume <게임 폴더>`로 Luau 스크립트를 실행하고,
//! 엔진 크레이트들을 Luau 라이브러리(gfx, input, audio 등)로 붙여 게임 루프를 돌린다.

use engine_platform::platform;

use crate::elume::Elume;

mod elume;

fn main() {
    if let Err(e) = platform::run("elume", Elume::new()) {
        eprintln!("{e}");
    }
}
