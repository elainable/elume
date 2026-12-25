--!nocheck
--[=[
	@class time

	Frame time and fixed-step updates, in seconds.
	Run fixed-step logic `steps()` times by `step()` each frame,
	and interpolate drawing with `alpha()`.
]=]
local time = {}

--[=[
	Waits for the next frame. Only this thread waits; other tasks keep running.

	@return number -- delta
]=]
function time.frame(): number end

--[=[
	Time since the last frame, at most 0.25.

	@return number
]=]
function time.delta(): number end

--[=[
	Time since start.

	@return number
]=]
function time.elapsed(): number end

--[=[
	The fixed step.

	@return number
]=]
function time.step(): number end

--[=[
	How many fixed steps to run this frame.

	@return number
]=]
function time.steps(): number end

--[=[
	Progress to the next fixed step, from 0 to 1.

	@return number
]=]
function time.alpha(): number end

--[=[
	Sets the fixed step.

	@param step number
]=]
function time.set_step(step: number) end

--[=[
	Caps frames per second. `nil` leaves it to vsync.

	@param fps number?
]=]
function time.set_limit(fps: number?) end

return time
