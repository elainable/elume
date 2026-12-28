# elume

A 2D game engine where Luau is the engine language. No editor: write `.luau`
files, run them with `elume`.

## Install

macOS, Linux

```sh
curl -fsSL https://raw.githubusercontent.com/elainable/elume/main/install.sh | sh
```

Windows

```powershell
irm https://raw.githubusercontent.com/elainable/elume/main/install.ps1 | iex
```

Both install into `~/.elume/bin`. Builds are on
[Releases](https://github.com/elainable/elume/releases).

From source, with Rust installed:

```sh
cargo install --git https://github.com/elainable/elume elume
```

## Start

```sh
elume new my_game
elume run my_game
```

```
my_game/
├── .config.luau    settings and require aliases
├── main.luau       entry
└── .elume/         types for the editor
```

```lua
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
```

`main.luau` runs top to bottom. `time.frame()` waits for the next frame, so the
game loop is a plain `while` loop. `task.spawn` runs more loops beside it, each
waiting for its own frames.

## Settings

The `elume` section of `.config.luau`. Every field is optional.

```lua
return {
	luau = {
		aliases = {
			elume = "./.elume",
		},
	},
	elume = {
		title = "my_game",
		size = { 1280, 720 },
		resizable = true,
		vsync = true,
		step = 1 / 60,
		main = "main.luau",
	},
}
```

| Field | Meaning |
|---|---|
| `title` | Window title |
| `size` | Window size in logical pixels |
| `resizable` | Whether the window can be resized |
| `vsync` | Wait for the display refresh |
| `step` | Fixed step in seconds, see `time.steps()` |
| `main` | Entry file |

## Modules

| Module | |
|---|---|
| `@elume/clipboard` | `get`, `set` |
| `@elume/gfx` | `background`, `color`, `gradient`, `layer`, `clip`, `push`, `pop`, `translate`, `rotate`, `scale`, `rect`, `circle`, `line`, `font`, `text`, `measure`, `image`, `region`, `sprite` |
| `@elume/input` | `down`, `pressed`, `repeated`, `released`, `mouse_down`, `mouse_pressed`, `mouse_released`, `mouse`, `wheel`, `text`, `composition`, `ime` |
| `@elume/task` | `spawn`, `delay`, `wait`, `cancel` |
| `@elume/time` | `frame`, `delta`, `elapsed`, `step`, `steps`, `alpha`, `set_step`, `set_limit` |
| `@elume/window` | `set_title`, `size`, `set_size`, `scale`, `fullscreen`, `set_fullscreen`, `set_cursor_visible`, `close` |
| `@elume` | all of the above |

Coordinates are logical pixels, (0, 0) at the top left with y growing down.
Colors are sRGB from 0 to 1. Keys are physical positions, so `"w"` is the same
key on every keyboard layout. Fonts and images are files in the project,
loaded with `gfx.font("font.ttf")` and `gfx.image("player.png")`. `gfx.font()`
with no path loads the system's default font. The full API with docs is in
`.elume/` of a new project.

## require

`require` follows Luau's
[require by string](https://rfcs.luau.org/require-by-string-aliases.html):
`./`, `../`, `@self` and aliases from `.config.luau`. `@elume` is provided by
the engine.

## Editor

[luau-lsp](https://github.com/JohnnyMorganz/luau-lsp) reads `.config.luau`, so
the `elume` alias points it at `.elume/` and `require("@elume/gfx")` gets
completion and type checking.

## Build

```sh
cargo run -- run samples/hello
cargo run -p engine-render
```

| Crate | |
|---|---|
| `elume` (`src/`) | CLI, Luau runtime and bindings |
| `engine_common` | Vectors and colors |
| `engine_platform` | Window, event loop, frame timing, input |
| `engine_render` | wgpu renderer |

API docs: `cargo doc --workspace --no-deps --open`.

## License

[Apache-2.0](LICENSE)
