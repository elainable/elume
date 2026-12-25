local gfx = require("@elume/gfx")
local input = require("@elume/input")

local player = { x = 400, y = 300, speed = 300 }

function player.update(step: number)
	local dx, dy = 0, 0

	if input.down("a") or input.down("left") then dx -= 1 end
	if input.down("d") or input.down("right") then dx += 1 end
	if input.down("w") or input.down("up") then dy -= 1 end
	if input.down("s") or input.down("down") then dy += 1 end

	player.x += dx * player.speed * step
	player.y += dy * player.speed * step
end

function player.draw()
	gfx.color(0.3, 0.7, 1.0)
	gfx.rect(player.x, player.y, 40, 40)
end

return player
