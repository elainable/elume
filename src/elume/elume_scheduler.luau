type Sleeper = {
	thread: thread,
	at: number,
	start: number,
	args: { n: number, [number]: any }?,
}

local waiting: { thread } = {}
local sleeping: { Sleeper } = {}
local elapsed = 0

local function resume(thread: thread, ...: any): string?
	local ok, err = coroutine.resume(thread, ...)
	if not ok then
		return debug.traceback(thread, tostring(err))
	end
	return nil
end

local function current(name: string): thread
	if not coroutine.isyieldable() then
		error(`{name} must be called from a task`, 3)
	end
	return coroutine.running()
end

local function threadOf(f: ((...any) -> ...any) | thread): thread
	return if type(f) == "thread" then f else coroutine.create(f)
end

local function frame(): number
	table.insert(waiting, current("time.frame"))
	return coroutine.yield()
end

local task = {}

function task.spawn(f: ((...any) -> ...any) | thread, ...: any): thread
	local thread = threadOf(f)
	local err = resume(thread, ...)
	if err then
		error(err, 0)
	end
	return thread
end

function task.delay(seconds: number, f: ((...any) -> ...any) | thread, ...: any): thread
	local thread = threadOf(f)
	table.insert(sleeping, {
		thread = thread,
		at = elapsed + seconds,
		start = elapsed,
		args = table.pack(...),
	})
	return thread
end

function task.wait(seconds: number?): number
	local thread = current("task.wait")
	table.insert(sleeping, {
		thread = thread,
		at = elapsed + (seconds or 0),
		start = elapsed,
	})
	return coroutine.yield()
end

function task.cancel(thread: thread)
	for i = #sleeping, 1, -1 do
		if sleeping[i].thread == thread then
			table.remove(sleeping, i)
		end
	end

	local i = table.find(waiting, thread)
	if i then
		table.remove(waiting, i)
	end

	coroutine.close(thread)
end

local function step(delta: number, now: number): string?
	elapsed = now

	local ready = waiting
	waiting = {}

	local due = {}
	for i = #sleeping, 1, -1 do
		if sleeping[i].at <= elapsed then
			table.insert(due, table.remove(sleeping, i))
		end
	end
	table.sort(due, function(a, b)
		return a.at < b.at
	end)

	for _, thread in ready do
		if coroutine.status(thread) ~= "suspended" then
			continue
		end

		local err = resume(thread, delta)
		if err then
			return err
		end
	end

	for _, sleeper in due do
		if coroutine.status(sleeper.thread) ~= "suspended" then
			continue
		end

		local args = sleeper.args
		local err = if args
			then resume(sleeper.thread, table.unpack(args, 1, args.n))
			else resume(sleeper.thread, elapsed - sleeper.start)
		if err then
			return err
		end
	end

	return nil
end

local function main(f: (...any) -> ...any): thread
	local thread = coroutine.create(f)
	table.insert(waiting, thread)
	return thread
end

return {
	task = table.freeze(task),
	frame = frame,
	step = step,
	main = main,
}
