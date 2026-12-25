--!nocheck
--[=[
	@class window

	The game window. Sizes are logical pixels.
]=]
local window = {}

--[=[
	@param title string
]=]
function window.set_title(title: string) end

--[=[
	@return number -- width
	@return number -- height
]=]
function window.size(): (number, number) end

--[=[
	Some platforms ignore it or apply it on the next frame.

	@param width number
	@param height number
]=]
function window.set_size(width: number, height: number) end

--[=[
	Physical pixels per logical pixel. 2 on Retina.

	@return number
]=]
function window.scale(): number end

--[=[
	@return boolean
]=]
function window.fullscreen(): boolean end

--[=[
	Borderless fullscreen on the current monitor.

	@param fullscreen boolean
]=]
function window.set_fullscreen(fullscreen: boolean) end

--[=[
	@param visible boolean
]=]
function window.set_cursor_visible(visible: boolean) end

--[=[
	Quits after this frame.
]=]
function window.close() end

return window
