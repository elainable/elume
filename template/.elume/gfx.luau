--- 그리기. 좌표는 논리 픽셀이고 왼쪽 위가 원점, y는 아래로. 색은 0..1 sRGB.
--- 매 프레임 그린 것만 화면에 나온다.
export type Gfx = {
	--- 바꿀 때까지 유지.
	background: (r: number, g: number, b: number) -> (),
	--- 이후 도형의 색. 바꿀 때까지 유지.
	color: (r: number, g: number, b: number, a: number?) -> (),
	--- 큰 층이 위에 그려진다. 매 프레임 0으로 돌아간다.
	layer: (layer: number) -> (),
	--- x, y는 회전 전 왼쪽 위. rotation은 가운데를 축으로 시계 방향, 라디안.
	rect: (x: number, y: number, width: number, height: number, rotation: number?) -> (),
	--- x, y는 중심.
	circle: (x: number, y: number, radius: number) -> (),
	--- thickness 기본 1.
	line: (x1: number, y1: number, x2: number, y2: number, thickness: number?) -> (),
}

return (nil :: any) :: Gfx
