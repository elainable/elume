--!nocheck
--[=[
	@class task

	Threads the engine resumes. `main.luau` is the first one.
	A thread that yields with `coroutine.yield` stays asleep until
	someone resumes it; only `time.frame`, `task.wait` and `task.delay`
	wake it from the engine.
]=]
local task = {}

--[=[
	Runs `f` now, until it yields or returns.

	@param f ((...any) -> ...any) | thread
	@param ... any -- passed to `f`
	@return thread
]=]
function task.spawn(f: ((...any) -> ...any) | thread, ...: any): thread end

--[=[
	Runs `f` after `seconds`.

	@param seconds number
	@param f ((...any) -> ...any) | thread
	@param ... any -- passed to `f`
	@return thread
]=]
function task.delay(seconds: number, f: ((...any) -> ...any) | thread, ...: any): thread end

--[=[
	Waits `seconds`, or one frame without it.

	@param seconds number?
	@return number -- time waited
]=]
function task.wait(seconds: number?): number end

--[=[
	Stops a thread from `spawn` or `delay` so it never resumes.

	@param thread thread
]=]
function task.cancel(thread: thread) end

return task
