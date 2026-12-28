--[=[
	@class elume

	Editor types for `@elume`. At runtime the engine provides `@elume` itself,
	so these files never run.
]=]
return {
	clipboard = require("@self/clipboard"),
	gfx = require("@self/gfx"),
	input = require("@self/input"),
	task = require("@self/task"),
	time = require("@self/time"),
	window = require("@self/window"),
}
