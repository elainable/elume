--!nocheck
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

--[=[
	@class input

	Keyboard and mouse state for this frame.
	Keys are physical positions, independent of the keyboard layout.
]=]
local input = {}

--[=[
	Whether the key is held.

	@param key Key
	@return boolean
]=]
function input.down(key: Key): boolean end

--[=[
	Whether the key went down this frame. Key repeat does not count.

	@param key Key
	@return boolean
]=]
function input.pressed(key: Key): boolean end

--[=[
	Whether the key went up this frame.

	@param key Key
	@return boolean
]=]
function input.released(key: Key): boolean end

--[=[
	Whether the mouse button is held.

	@param button Button
	@return boolean
]=]
function input.mouse_down(button: Button): boolean end

--[=[
	Whether the mouse button went down this frame.

	@param button Button
	@return boolean
]=]
function input.mouse_pressed(button: Button): boolean end

--[=[
	Whether the mouse button went up this frame.

	@param button Button
	@return boolean
]=]
function input.mouse_released(button: Button): boolean end

--[=[
	The mouse position in logical pixels.

	@return number -- x
	@return number -- y
]=]
function input.mouse(): (number, number) end

--[=[
	How far the wheel turned this frame, in lines.

	@return number -- x
	@return number -- y
]=]
function input.wheel(): (number, number) end

--[=[
	The text typed this frame.

	@return string
]=]
function input.text(): string end

return input
