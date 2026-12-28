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
	@interface Image
	@within gfx
	.width number -- pixels
	.height number -- pixels

	A PNG or JPEG loaded by `gfx.image`, or a part of one from `gfx.region`.
]=]
export type Image = { read width: number, read height: number }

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
	Fades the color of each shape drawn after it into another across the shape's
	own box, from the `gfx.color` side to this one. Call it with nothing to stop.
	Resets every frame.

	@param r number?
	@param g number?
	@param b number?
	@param a number? -- defaults to 1
	@param rotation number? -- clockwise radians; 0 runs left to right
	@param x number? -- moves the middle of the fade, a fraction of the box
	@param y number?
]=]
function gfx.gradient(
	r: number?,
	g: number?,
	b: number?,
	a: number?,
	rotation: number?,
	x: number?,
	y: number?
) end

--[=[
	Sets the layer of the shapes drawn after it. Higher layers are drawn on top.
	Resets to 0 every frame.

	@param layer number
]=]
function gfx.layer(layer: number) end

--[=[
	Hides what is drawn after it outside a rectangle. Call it with nothing to stop.
	Clips do not nest: a new one replaces the last. The rectangle goes through
	the transform set when it is called, so it can turn; transforms set after
	it do not move it.

	@param x number? -- left
	@param y number? -- top
	@param width number?
	@param height number?
]=]
function gfx.clip(x: number?, y: number?, width: number?, height: number?) end

--[=[
	Saves the current transform, to bring it back with `gfx.pop`.
	The transform resets every frame.
]=]
function gfx.push() end

--[=[
	Brings back the transform saved by the last `gfx.push`.
]=]
function gfx.pop() end

--[=[
	Moves what is drawn after it, along the current rotation and scale.

	@param x number
	@param y number
]=]
function gfx.translate(x: number, y: number) end

--[=[
	Turns what is drawn after it clockwise around the current origin.

	@param angle number -- radians
]=]
function gfx.rotate(angle: number) end

--[=[
	Scales what is drawn after it from the current origin, the same on both axes.

	@param factor number
]=]
function gfx.scale(factor: number) end

--[=[
	Draws a rectangle, with rounded corners if `radius` is given, and only its
	outline if `stroke` is given.

	@param x number -- left before rotation
	@param y number -- top before rotation
	@param width number
	@param height number
	@param rotation number? -- clockwise around the center, radians
	@param radius number? -- corner radius, defaults to 0
	@param stroke number? -- outline width inside the rectangle, 0 fills it
]=]
function gfx.rect(
	x: number,
	y: number,
	width: number,
	height: number,
	rotation: number?,
	radius: number?,
	stroke: number?
) end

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
	Without a path, loads the system's default font.

	@param path string? -- defaults to the system font
	@return Font
]=]
function gfx.font(path: string?): Font end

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

--[=[
	Loads a PNG or JPEG. The path is relative to the project folder.

	@param path string
	@return Image
]=]
function gfx.image(path: string): Image end

--[=[
	A part of an image, for sprite sheets.

	@param image Image
	@param x number -- left, image pixels
	@param y number -- top, image pixels
	@param width number -- image pixels
	@param height number -- image pixels
	@return Image
]=]
function gfx.region(image: Image, x: number, y: number, width: number, height: number): Image end

--[=[
	Draws an image tinted by the current color.

	@param image Image
	@param x number -- left before rotation
	@param y number -- top before rotation
	@param width number? -- defaults to the image width
	@param height number? -- defaults to the image height
	@param rotation number? -- clockwise around the center, radians
	@param radius number? -- corner radius, defaults to 0
]=]
function gfx.sprite(
	image: Image,
	x: number,
	y: number,
	width: number?,
	height: number?,
	rotation: number?,
	radius: number?
) end

return gfx
