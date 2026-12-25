--!nocheck
--[=[
	@class gfx

	Drawing. Coordinates are logical pixels, (0, 0) at the top left with y growing down.
	Colors are sRGB from 0 to 1. Only what is drawn during a frame shows in that frame.
]=]
local gfx = {}

--[=[
	@interface Font
	@within gfx

	A font loaded by `gfx.font`.
]=]
export type Font = { __font: never }

--[=[
	Sets the background color. Stays until changed.

	@param r number
	@param g number
	@param b number
]=]
function gfx.background(r: number, g: number, b: number) end

--[=[
	Sets the color of the shapes drawn after it. Stays until changed.

	@param r number
	@param g number
	@param b number
	@param a number? -- defaults to 1
]=]
function gfx.color(r: number, g: number, b: number, a: number?) end

--[=[
	Sets the layer of the shapes drawn after it. Higher layers are drawn on top.
	Resets to 0 every frame.

	@param layer number
]=]
function gfx.layer(layer: number) end

--[=[
	Hides what is drawn after it outside a rectangle. Call it with nothing to stop.
	Clips do not nest: a new one replaces the last.

	@param x number? -- left
	@param y number? -- top
	@param width number?
	@param height number?
]=]
function gfx.clip(x: number?, y: number?, width: number?, height: number?) end

--[=[
	Draws a rectangle, with rounded corners if `radius` is given.

	@param x number -- left before rotation
	@param y number -- top before rotation
	@param width number
	@param height number
	@param rotation number? -- clockwise around the center, radians
	@param radius number? -- corner radius, defaults to 0
]=]
function gfx.rect(x: number, y: number, width: number, height: number, rotation: number?, radius: number?) end

--[=[
	Draws a circle with a one pixel soft edge.

	@param x number -- center
	@param y number -- center
	@param radius number
]=]
function gfx.circle(x: number, y: number, radius: number) end

--[=[
	Draws a line with square ends.

	@param x1 number
	@param y1 number
	@param x2 number
	@param y2 number
	@param thickness number? -- defaults to 1
]=]
function gfx.line(x1: number, y1: number, x2: number, y2: number, thickness: number?) end

--[=[
	Loads a TrueType or OpenType font. The path is relative to the project folder.

	@param path string
	@return Font
]=]
function gfx.font(path: string): Font end

--[=[
	Draws text in the current color. `\n` starts a new line.

	@param font Font
	@param text string
	@param x number -- left
	@param y number -- top
	@param size number -- font size
]=]
function gfx.text(font: Font, text: string, x: number, y: number, size: number) end

--[=[
	The size `gfx.text` takes.

	@param font Font
	@param text string
	@param size number -- font size
	@return number -- width
	@return number -- height
]=]
function gfx.measure(font: Font, text: string, size: number): (number, number) end

return gfx
