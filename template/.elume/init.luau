--[=[
	@class elume

	Editor types for `@elume`. At runtime the engine provides `@elume` itself,
	so these files never run.
]=]
return {
	gfx = require("@self/gfx"),
	input = require("@self/input"),
	time = require("@self/time"),
	window = require("@self/window"),
}
