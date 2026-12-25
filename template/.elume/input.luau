export type Key =
	| "a"
	| "b"
	| "c"
	| "d"
	| "e"
	| "f"
	| "g"
	| "h"
	| "i"
	| "j"
	| "k"
	| "l"
	| "m"
	| "n"
	| "o"
	| "p"
	| "q"
	| "r"
	| "s"
	| "t"
	| "u"
	| "v"
	| "w"
	| "x"
	| "y"
	| "z"
	| "0"
	| "1"
	| "2"
	| "3"
	| "4"
	| "5"
	| "6"
	| "7"
	| "8"
	| "9"
	| "f1"
	| "f2"
	| "f3"
	| "f4"
	| "f5"
	| "f6"
	| "f7"
	| "f8"
	| "f9"
	| "f10"
	| "f11"
	| "f12"
	| "space"
	| "enter"
	| "escape"
	| "tab"
	| "backspace"
	| "delete"
	| "insert"
	| "home"
	| "end"
	| "pageup"
	| "pagedown"
	| "left"
	| "right"
	| "up"
	| "down"
	| "lshift"
	| "rshift"
	| "lctrl"
	| "rctrl"
	| "lalt"
	| "ralt"
	| "minus"
	| "equal"
	| "comma"
	| "period"
	| "slash"
	| "backslash"
	| "semicolon"
	| "quote"
	| "backquote"
	| "lbracket"
	| "rbracket"

export type Button = "left" | "right" | "middle" | "back" | "forward"

--- 이번 프레임의 키보드·마우스. 키는 자판 배열과 상관없는 물리 위치.
export type Input = {
	--- 눌려 있는 동안 true.
	down: (key: Key) -> boolean,
	--- 이번 프레임에 막 눌림. 꾹 누를 때 반복 입력은 치지 않는다.
	pressed: (key: Key) -> boolean,
	--- 이번 프레임에 막 뗌.
	released: (key: Key) -> boolean,
	mouse_down: (button: Button) -> boolean,
	mouse_pressed: (button: Button) -> boolean,
	mouse_released: (button: Button) -> boolean,
	--- 논리 픽셀.
	mouse: () -> (number, number),
	--- 이번 프레임에 굴린 양, 줄.
	wheel: () -> (number, number),
	--- 이번 프레임에 입력된 글자.
	text: () -> string,
}

return (nil :: any) :: Input
