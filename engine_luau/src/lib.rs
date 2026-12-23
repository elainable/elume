//! Luau 런타임(mlua): 스크립트 로드, update/draw 호출, 엔진 API(gfx, input, audio 등) 노출.
//! 그리기 호출은 core의 명령 목록에 쌓기만 하고, 다른 시스템에는 직접 의존하지 않는다.
