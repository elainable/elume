local gfx = require("@elume/gfx")
local input = require("@elume/input")
local time = require("@elume/time")
local window = require("@elume/window")
local player = require("@self/player")

window.set_title("hello")
gfx.background(0.1, 0.1, 0.12)

while true do
	if input.pressed("escape") then
		window.close()
	end

	if input.pressed("f") then
		window.set_fullscreen(not window.fullscreen())
	end

	for _ = 1, time.steps() do
		player.update(time.step())
	end

	gfx.color(0.9, 0.3, 0.4)
	gfx.rect(100, 100, 200, 120, time.elapsed())

	local x, y = input.mouse()

	gfx.color(0.4, 0.9, 0.5)
	gfx.circle(x, y, 30)

	player.draw()
	time.frame()
end
