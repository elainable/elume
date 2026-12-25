--- 프레임 시간과 고정 간격 업데이트. 시간은 초.
export type Time = {
	--- 다음 프레임까지 기다린다. delta를 돌려준다.
	frame: () -> number,
	--- 지난 프레임부터, 최대 0.25.
	delta: () -> number,
	--- 시작부터.
	elapsed: () -> number,
	--- 고정 간격.
	step: () -> number,
	--- 이번 프레임에 고정 간격 로직을 돌릴 횟수.
	steps: () -> number,
	--- 다음 고정 간격까지 진행률, 0..1. 그릴 때 보간에 쓴다.
	alpha: () -> number,
	set_step: (step: number) -> (),
	--- 초당 프레임 상한. nil이면 vsync에 맡긴다.
	set_limit: (fps: number?) -> (),
}

return (nil :: any) :: Time
