--- 게임 창. 크기는 논리 픽셀.
export type Window = {
	set_title: (title: string) -> (),
	size: () -> (number, number),
	--- 플랫폼에 따라 무시되거나 다음 프레임에 바뀐다.
	set_size: (width: number, height: number) -> (),
	--- 논리 픽셀 하나가 물리 픽셀 몇 개인지. Retina는 2.
	scale: () -> number,
	fullscreen: () -> boolean,
	set_fullscreen: (fullscreen: boolean) -> (),
	set_cursor_visible: (visible: boolean) -> (),
	--- 이번 프레임이 끝나면 종료.
	close: () -> (),
}

return (nil :: any) :: Window
