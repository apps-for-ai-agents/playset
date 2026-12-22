# Playset design

Playset is a small 3D game engine that a coding agent drives. A game is one JavaScript file (plus
optional extra files). The same file runs in the native player (macOS, Windows, Linux), headless
in the playtester, and in the browser. Code has no comments by project rule; this file explains
how the parts work and why.

## Goals that decide trade-offs

1. What people see. A game written by an agent in one short session must look like a polished
   stylized indie game, not a tech demo. Good defaults beat options: lighting, sky, fog, shadows,
   bloom, palette, models, camera, juice and sound are good before the agent touches anything.
2. What the agent sees. Every mistake comes back as text with a line number, a number and a fix.
   The agent can look at its game (screenshots, contact sheets of clips) and can ask a bot to play
   it.
3. Small and fast. One native binary measured in MB, first frame in seconds, 60 fps in a laptop
   browser, headless play much faster than real time.

## Crates

| crate | what | owner area |
|---|---|---|
| `playset-scene` | seam types shared by everyone: `Vertex`, `MeshData`, `Instance`, `Camera`, `Environment` (+ presets, named colors), `PointLight`, `Particle`, `HudItem`, `Frame`, `Input`, `AudioCmd` | lead |
| `playset-core` | the world: entities, tags, transforms, prefab spawning, physics wiring, controllers, AI behaviours, events, timers, tweens, camera rigs, juice, HUD list, game status; the op table scripts call; produces `Frame` and `AudioCmd`s | spine |
| `playset-script` | native script host (QuickJS via rquickjs), `prelude.js` (the JS API, shared with the web), `Game` = core + script, the thing the CLI, playtester and MCP use | spine |
| `playset-physics` | rapier3d wrapper, character/kart/marble/twin-stick/flyer controllers, contacts, ray and overlap queries | physics |
| `playset-mesh` | procedural low-poly meshes and prefabs (nature, props, buildings, characters, vehicles, game pieces), composite models, tracks, terrain, part animation rigs | assets |
| `playset-render` | wgpu renderer: lighting, shadows, sky, fog, water, bloom, AO, tone mapping, outlines, particles, HUD text; targets offscreen, a native window and a web canvas (WebGPU or WebGL2) | render |
| `playset-fx` | particle simulation and particle presets (explosion, dust, sparkle, smoke, confetti, splash, fire, trail...) | render |
| `playset-audio` | synth sfx presets, generative music, mixer, native output (feature `device`), offline WAV render | audio |
| `playset-playtest` | headless bots per controller type, tunable sweeps, analysers, reports with numbers and fixes | agentx |
| `playset-web` | wasm-bindgen runtime: core + renderer + audio in the browser, browser JS runs the game file against the same op table, input, single-file HTML export | web |
| `playset` | the CLI binary: `run`, `check`, `playtest`, `shot`, `clip`, `export`, `new`, `mcp`, `bench` | spine (run window), agentx (mcp, check, playtest, shot, clip), web (export) |

Dependencies point one way: `scene` <- `mesh`, `physics`, `fx`, `render`, `audio` <- `core` <-
`script` <- `playtest` <- `playset`; `web` uses `core`, `render`, `audio`, `mesh`, `fx`, never
`script` (the browser runs the game file itself).

## Seams

The types in `playset-scene` and the public functions stubbed in each crate on day one are the
contract between areas. An owner may add to its crate's public API freely. Changing or removing a
public item other areas use needs a note to the lead first.

- **Render**: `Renderer::upload_mesh(id, &MeshData)` once per mesh, then `Renderer::render(&Frame)`
  each frame; `capture()` returns RGBA8 for screenshots and clips. Meshes carry their colour and
  material per vertex (`Vertex.mat = [roughness, metallic, emissive, baked_ao]`), so one prefab
  can have a glowing window and a rough wall. `Instance.tint` multiplies the vertex colour and
  `Instance.emissive` adds glow (hit flashes). All colours inside the engine are linear;
  `parse_color` converts names and `#hex` from sRGB.
- **Mesh**: `prefab(name, params) -> Prefab` returns parts (each with a pivot), a collider hint, a
  rig and flags. `animate(rig, part, state)` returns the local transform of a part for a pose
  (walk cycle, wheel spin, wing flap, idle bob), driven by core from controller state.
- **Physics**: `PhysicsWorld` with bodies, controllers driven by `ControlInput` each step,
  contact events, ray and sphere queries.
- **Fx**: `Fx::emit(preset, pos, opts)`, `update(dt)`, `particles(&mut out)`.
- **Audio**: core emits `AudioCmd`s; `Mixer::handle` and `Mixer::render(&mut [f32])` (interleaved
  stereo). The native player feeds a device; the web feeds WebAudio; `clip` renders offline.
- **Input**: `Input` is the only way a game is driven. Keyboard, mouse, gamepad, touch and the
  playtest bots all produce `Input`. So whatever a person can do, a bot can do.
- **Script**: core exposes one op table. The native host binds it into QuickJS; the web host binds
  the same table to browser JS through wasm-bindgen. `prelude.js` is the JS API on top of the ops
  and is the same file in both hosts.

## Simulation loop

Fixed step at 60 Hz. Per step: input is set; the script tick runs (`prelude.js` dispatches the
events of the previous step, timers and update callbacks); core steps controllers, AI, physics,
tweens, animation, particles and the camera rig; the step ends with new events queued for the
next tick. Rendering reads `Core::frame()` after a step. Randomness comes only from the seeded
`g.rand` and core's own seeded RNG, so a game run is reproducible from (file, seed, inputs) on one
platform.

## Script API (direction for the spine; the spine owns the final form)

A game is one file, `game.js`. Top-level code runs once at start and builds the scene; callbacks
do the rest. The global is `g`. Everything an agent needs is reachable from `g`, options are plain
objects, units are metres and seconds, Y is up.

```js
g.title("Marble Mayhem")
g.world({ sky: "sunset", fog: 0.6, ground: "grass" })
const ball = g.spawn("marble", { at: [0, 3, 0], color: "crimson", control: "marble", tag: "player" })
g.camera.follow(ball, { distance: 9, height: 4 })
for (let i = 0; i < 12; i++) g.spawn("coin", { at: [i * 3, 1, 0], tag: "coin" })
g.spawn("flag", { at: [40, 0, 0], tag: "goal" })
ball.onTouch("coin", c => { c.destroy(); g.score += 1; g.sfx("coin"); g.fx("sparkle", c.pos) })
ball.onTouch("goal", () => g.win("Finished in " + g.time.toFixed(1) + " s"))
g.onUpdate(dt => { if (ball.pos[1] < -10) g.lose("fell off") })
g.music("upbeat")
```

Pieces the API must cover, all with defaults that already look and feel good:

- World: sky preset, fog, sun, ground, water, terrain, track (spline road with walls, kart AI
  path and checkpoints), time of day.
- Spawning: built-in prefabs by name, primitives, composite models (`g.model(name, parts)`),
  colour, scale, rotation, physics body, controller, AI behaviour, tags, `data`.
- Controllers: `platformer`, `kart`, `marble`, `twinstick`, `topdown`, `flyer`; AI: `chase`,
  `patrol`, `wander`, `path`, `turret`, `racer`, `flee`.
- Events: touch/enter/exit by tag, hit, death, timers (`g.after`, `g.every`), `g.onUpdate`, key
  and pointer events, pointer picking (ray into the world).
- Game flow: score, health, lives, timer, waves, `g.win`, `g.lose`, `g.restart`, simple states
  (title, playing, over) with a default title card and end card.
- HUD: immediate-mode `g.ui.*` plus built-ins (score, timer, health, banner, world-space labels
  and health bars).
- Juice: `g.shake`, `g.hitstop`, `g.slowmo`, `g.flash`, `e.squash`, `g.tween` with easings,
  `g.fx(preset, pos)`.
- Audio: `g.sfx(name, opts)`, `g.music(style, opts)`, engine loops.
- Playtest hooks: tags `player`, `goal`, `enemy`, `pickup`, `hazard`, `checkpoint`;
  `g.tune(name, value, {min, max})` declares a tunable the playtester can sweep;
  `g.metric(name, value)` records a number the report shows over time;
  `g.goal("text")` says in words what winning means.

## Areas

### Spine: core, script, native player
(owner writes)

### Physics and controllers
(owner writes)

### Assets: meshes, prefabs, rigs
(owner writes)

### Renderer and look
(owner writes)

### Audio
(owner writes)

### Agent experience: playtest, MCP, shots and clips
(owner writes)

### Web runtime and export

A game is played in the browser from one self-contained HTML file. The engine runs there as
WebAssembly (core, physics, mesh, fx, renderer, audio mixer); the game file runs in the
browser's own JS engine through the same `prelude.js` the native host uses.

**Files.** `crates/playset-web` (the wasm-bindgen `Runtime`), `web/page.html` (page template),
`web/host.js` (loader, input, loop, audio, overlays), `web/worklet.js` (AudioWorklet),
`web/site/index.html` (gallery template), `web/build.sh` (wasm build), `web/test/` (Playwright
harness, run scripts, fixture games), `crates/playset/src/export.rs` and `site.rs`,
`crates/playset/build.rs`.

**Build.** `web/build.sh` runs `cargo build --profile wasm --target wasm32-unknown-unknown -p
playset-web` (opt-level `s`, fat LTO, `panic = abort`; `strip` is turned off for this one build so
wasm-bindgen can read the target features, wasm-opt strips afterwards), then `wasm-bindgen
--target no-modules` 0.2.130 (must equal the crate version, pinned with `=0.2.130`), then
`wasm-opt -Oz` (binaryen 133 via the `wasm-opt` crate on the box, Homebrew 134 on the Mac). It
writes `playset_web_bg.wasm`, its raw-deflate copy, the glue `playset_web.js` and `runtime.json`
(sizes) into `web/dist/` or `$PLAYSET_WEB_DIST`. `crates/playset/build.rs` embeds whatever is in
that folder; when it is empty the binary still builds and `playset export` says how to build the
runtime. `dist/` is not committed, so a release build runs `web/build.sh` first. The prelude is
compiled into the wasm (`crates/playset-web/build.rs` copies `crates/playset-script/js/prelude.js`,
or `web/stub/prelude.js` when it is missing), so the op table and the prelude in one export always
match.

**Exported page.** `playset export game.js -o game.html` fills six slots in `web/page.html`:
`ps-meta` (title, seed, backend override, as JSON), `ps-wasm` (base64 of the raw-deflated wasm with
`data-codec="deflate-raw"` and `data-size`), `ps-game` (`{name, source}` as JSON with `<`, `>`, `&`
escaped, so any source text is safe inside a script tag and round-trips exactly), `ps-worklet`,
`ps-glue` and `ps-host` (our own JS, with `</script` escaped). The title comes from the first
`g.title("...")` in the source, else the file or folder name. The file works from `file://` and
from any static host; nothing is fetched.

**Boot.** `host.js` decodes base64 (`Uint8Array.fromBase64` or `atob`), inflates with
`DecompressionStream('deflate-raw')` while the loading bar follows the bytes, compiles with
`WebAssembly.compile`, initialises the glue, sizes the canvas (device pixel ratio capped at 2 and a
budget of 2.4 MP, `#pixels=` overrides), picks the backend, creates the `Runtime`, binds the ops,
runs `prelude.js` then the game as dynamic classic scripts (`//# sourceURL=game.js`, so stack
frames and `ErrorEvent.lineno` carry game lines), calls `finish_load`, renders one frame and shows
the title card. `__playset` on `window` exposes phase times, frames, steps, backend, adapter and
errors for the harness.

**Backend.** WebGPU first, WebGL2 automatically. JS asks `navigator.gpu.requestAdapter()` up to
three times (a fresh Chromium on Linux returned no adapter on the first call), then passes
`webgpu` or `webgl2` to the renderer through `RenderOptions.backends`. If creating the WebGPU
renderer still fails, the canvas is replaced by a fresh one (a canvas that had a `webgpu` context
cannot get `webgl2`) and WebGL2 is tried. `#backend=webgl2` forces WebGL2.

**Ops.** `Runtime::op(id, json)` decodes a JSON array into `Val`s, calls
`playset_core::ops::call` and returns JSON (empty string for `Nil`, read as `undefined`). The
host exposes `__ps(id, ...args)`, `__ps_ops` (names), `__ops.<name>(...args)` and `__ps_host =
"web"`; `prelude.js` runs unchanged. An op error becomes a JS `Error` created inside the call, so
its stack holds the `game.js` frame and the overlay shows the game line. JSON both ways is simple
and fast enough for now (`stepMs` in the harness shows the whole script tick); a typed fast path
for hot getters is the first optimisation if profiles ask for it.

**Loop.** Fixed 60 Hz steps on `requestAnimationFrame`, at most 4 steps per frame (the rest of
the backlog is dropped so a slow frame never spirals), one render per animation frame. Per step:
poll input, `set_input`, `__playsetTick` (the prelude calls the `begin` and `end` ops itself; the
host steps core from Rust only when no tick exists), drain audio commands, print `g.log` lines to
the console as `[game] ...`, and restart when core asks: a new `Core` (with `skip_title`, the
old mesh registry moved over so uploaded meshes stay valid), then prelude and game run again. A
hidden tab pauses; on return the accumulator restarts so there is no catch-up burst. At 120 Hz
displays a 60 Hz state is drawn twice; interpolation needs previous transforms from core
(not done).

**Title card and chrome.** The page owns the title screen (core runs with `skip_title`): the
first rendered frame of the game sits behind a dark radial veil, the title, "Made with Playset",
a large Play button ("Tap to play" on touch) and the controls hint. The click is the user gesture
that unlocks audio and, for games that declare mouse look, pointer lock. While playing there is a
fullscreen button (hidden where the Fullscreen API is missing), a mute button (also `M`), a hint
bar that fades after 6 s, and a pause veil when the tab was hidden or pointer lock was lost. The
error overlay names the kind (script error, engine error), the message, `game.js, line L, column
C` and five source lines with the failing one marked; panics in Rust reach it through a panic
hook. Fonts are the system stack (`ui-rounded`/SF Rounded on Apple, Noto or Segoe elsewhere): no
font files are shipped, so there is nothing to license.

**Input.** One packed `Float32Array` of 14 numbers and a key string per step become
`playset_scene::Input` (`crates/playset-web/src/input.rs`, unit-tested):
- move: WASD or arrows; `move_dir[1] > 0` is forward. Diagonals are normalised.
- jump Space; fire left mouse button or F; action E; alt Shift or right mouse button; pause Esc or P.
- `pointer` is the mouse position in [0, 1] from the top-left corner (core's `pointer_ray`
  convention), `pointer_down` the left button.
- `keys` holds layout-independent lowercase names from `KeyboardEvent.code` (`w`, `e`, `1`,
  `space`, `arrowup`, `shift`), which is what `Core::key_down` compares.
- Gamepad (standard mapping): left stick or d-pad move, right stick `aim` (with `aim_active`),
  A jump, B action, X or RT fire, Y, bumpers or LT alt, Start pause; radial dead zone 0.15.
- Touch: the first touch shows a floating stick on the left half (radius 56 px) and round buttons
  on the right for the actions the game declares, jump largest.
Arrow keys, Space and Tab do not scroll the page; focus loss releases every key.

**Controls hint.** From `Runtime::controls()`: until the spine exposes declared controls it maps
the player's controller kind to labels (platformer run/jump, kart drive/drift/hop, marble
roll/jump, twinstick move/shoot/dash, topdown move/use, flyer steer/climb/boost). The same labels
name the touch buttons.

**Audio.** The mixer runs in the wasm on the main thread. With an AudioWorklet the main thread
keeps about 60 ms of interleaved stereo queued in the worklet (rendered on each animation frame
and whenever the worklet reports what it played), with transfer of the buffers so nothing is
copied twice. The worklet module is loaded from a `data:` URL: a `blob:` URL fails on `file://`
pages (opaque origin) in Chromium. Without AudioWorklet (insecure http origins, old browsers)
a ScriptProcessorNode of 1024 frames pulls from the mixer directly. Commands that arrive before
the click (music started by top-level code) are kept, sfx are dropped. A hidden tab suspends the
context. Moving the mixer into the worklet (its own small wasm) would make audio immune to
main-thread stalls; it is the next step if the harness shows underruns.

**Gallery.** `playset site <games-dir> -o <out>` takes every `<games-dir>/<name>/game.js` with
optional `prompt.txt` or `prompt.md`, `meta.json` (`title`, `prompt`, `description`, `order`) and
`cover.png`/`shot.png`/`screenshot.png`, and writes `<out>/index.html` (cards with cover, title,
the prompt, Play link and file size), `<out>/<slug>/index.html` (the exported game, with
`og:image` and the prompt as description) and `.nojekyll`, ready for GitHub Pages.
`node web/test/harness.js --covers <games-dir> --playset <bin>` makes covers from the canvas
after 4 s of play.

**Harness.** `web/test/harness.js` (Playwright, Chromium) opens each exported page twice, once as
is and once with `navigator.gpu` removed so the WebGL2 fallback is the real path, and records:
backend and adapter, time to first frame and its phases (unpack, compile, GPU, script), fps and
frame time p50/p95/max over N seconds of play with a scripted key sequence, sim steps per second,
average script-step and render CPU time, audio path, game errors with lines, console errors and
warnings, a page screenshot of the title card and of play, and a readback of the canvas itself
(`toDataURL` right after the frame is submitted). It also measures an empty page first, so the
browser's own frame rate in that environment is known. `web/test/run-box.sh` builds, exports
the fixtures and `examples/*.js`, and runs it on the box; `web/test/run-mac.sh` runs it on the Mac
through `mac-heavy.sh` with Chrome for Testing headless (Metal).
Profiles: `linux-vulkan` (`--enable-unsafe-webgpu --enable-features=Vulkan,VulkanFromANGLE,
DefaultANGLEVulkan --use-vulkan=native --use-angle=vulkan --ignore-gpu-blocklist
--disable-vulkan-surface --disable-gpu-sandbox`): WebGPU and WebGL2 both run on the RTX 3070, but
headless frame pacing on the shared box is uneven (an empty page measures 21 to 57 fps) and page
screenshots come back fully transparent, so on the box trust the canvas readback and read fps
against the baseline; `linux-vulkan-uncapped` adds `--disable-gpu-vsync --disable-frame-rate-limit`
to measure throughput; `linux-swiftshader` is software WebGL2; `linux-swiftshader-webgpu`
(`--use-webgpu-adapter=swiftshader`) starts but its frames are not usable; without
`--disable-vulkan-surface` neither API starts. `mac` (Chrome for Testing headless on Apple M4 Max,
Metal) gives steady 60 Hz and correct screenshots, so Mac numbers are the ones that stand for "a
laptop".

**Size.** See the numbers in the web notes and the latest report; the top contributors come
from `twiggy top` on a names-preserving build (`PLAYSET_KEEP_NAMES=1 web/build.sh`).

### Packaging and numbers
(owner writes)
