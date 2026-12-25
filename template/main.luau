local gfx = require("@elume/gfx")
local input = require("@elume/input")
local time = require("@elume/time")
local window = require("@elume/window")

gfx.background(0.1, 0.1, 0.12)

while true do
	if input.pressed("escape") then
		window.close()
	end

	local x, y = input.mouse()

	gfx.color(0.4, 0.9, 0.5)
	gfx.circle(x, y, 30)

	time.frame()
end
