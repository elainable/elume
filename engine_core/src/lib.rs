//! 엔진 공용 타입: 벡터, 리소스 핸들, 그리기 명령 목록.
//! 다른 엔진 크레이트가 모두 이걸 기준으로 주고받는다. 다른 engine 크레이트에 의존하지 않는다.

pub mod color;
pub mod draw;
pub mod vector;
