//! elume: Luau 런타임. `elume <게임 폴더 또는 .luau 파일>`로 게임을 실행한다.
//! 폴더면 그 안의 `init.luau`가 시작점이고, 엔진은 `require("@elume/gfx")`처럼 꺼내 쓴다.

use std::env;
use std::process::ExitCode;

use engine_platform::platform;

use crate::elume::Elume;

mod elume;

fn main() -> ExitCode {
    let path = env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let elume = match Elume::new(&path) {
        Ok(elume) => elume,
        Err(e) => return fail(e),
    };

    match platform::run("elume", elume) {
        Ok(Elume { error: Some(e), .. }) => fail(e),
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => fail(e),
    }
}

fn fail(error: impl std::fmt::Display) -> ExitCode {
    eprintln!("{error}");
    ExitCode::FAILURE
}
