--!nocheck
--[=[
	@class clipboard

	The system clipboard, as text.
]=]
local clipboard = {}

--[=[
	The text on the clipboard, or nil when it holds none.

	@return string?
]=]
function clipboard.get(): string? end

--[=[
	Puts text on the clipboard.

	@param text string
]=]
function clipboard.set(text: string) end

return clipboard
