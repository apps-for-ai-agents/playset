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

**Shape.** `playset-core` owns the game state (`Core`); it has no JS in it. `playset-script` runs
`game.js` in QuickJS and talks to `Core` only through the op table. The web host does the same
through wasm-bindgen. `crates/playset/src/run.rs` is the native player. Modules of `playset-core`:
`world` (generational entity store: 20-bit index + 12-bit generation, FIFO reuse after 64 frees so
stale ids fail loudly), `spawn` (prefabs, primitives, composite models, bodies, controllers),
`control` (Input to controller intents), `ai`, `events` (touches, damage, death, tag rules),
`tween`, `juice`, `camera`, `hud`, `frame`, `track`, `scatter`, `ops`, `val`, `rng`.

**Step order** (one call of `__ps_tick` = one fixed 1/60 s step). The host sets `Input`, then the
prelude calls op `begin`: title/end card handling, hitstop, slow motion, timers, key and click
edges; `begin` returns the queued events as flat 4-tuples `[handler, a, b, x]` that the prelude
dispatches to JS callbacks; then JS tweens and `g.onUpdate` callbacks run; then op `end`: player
controllers from input, AI, projectiles, physics step, pose sync, lifetimes, touch enter/leave
diff, tweens, laps, falls and respawn, particles, juice, squash springs, HUD popups, status,
camera rig. Events found in `end` are delivered at the next `begin`, so a handler never runs in
the middle of physics and there is no ordering trap between spawn and callbacks.

**Op table.** `playset_core::ops::OPS` is a static list of `(name, fn(&mut Core, &[Val]) ->
Result<Val, String>)`. `Val` is the only boundary type (nil, bool, number, string, list, map) and
converts to and from JSON, so the web host can pass JSON strings. Native binding: one QuickJS
function `__ps(id, ...args)` plus the array `__ps_ops` of names. Web binding:
`globalThis.__ops.<name>(...args)`. The prelude accepts either. Errors from ops are thrown as JS
`Error`s, so the stack points at the line of `game.js` that made the call; the native host turns
that into `ScriptError { file, line, column, source_line, hint }` with a did-you-mean hint. The
list of ops is `g.names("ops")`.

**Host contract.** (1) Create `Core::with_options`. (2) Define `__ps`/`__ps_ops` (or `__ops`),
`__ps_host` and `__ps_file`. (3) Evaluate `crates/playset-script/js/prelude.js`, then the game
file. (4) Per fixed step: `core.set_input(&input)`, call `__ps_tick()` (alias
`__playsetTick(dt)`; the dt is ignored, core owns time). Do not call `begin_step`/`end_step` from
Rust as well. (5) Render `core.frame()`; upload `take_new_meshes()` first. (6) Feed
`take_audio()` to the mixer. (7) After a tick, if `core.restart_requested()`, build a new `Core`
with `skip_title`, move `meshes` over and run the prelude and game again in a fresh context.
Restart is a reload, so no game state leaks between runs. Native: the QuickJS interrupt handler
stops a step after 2 s and loading after 5 s ("infinite loop?" hint); memory limit 512 MB;
`Math.random` is replaced by a seeded generator.

**Conventions shared with physics and assets.** Y up, metres, seconds, angles in degrees at the
JS surface. Models face +Z; yaw = atan2(x, z); `e.forward` = rot * +Z. For controlled walkers,
karts and movers the physics pose is the feet point, so `e.pos` of a player is where it stands;
marble and flyer report their centre. Each entity keeps `pose_off` (entity origin to physics pose)
so `e.pos = pose - rot * pose_off`. Prefab parts are drawn as `entity_model * local *
prefab.pose(anim)[i]`; core integrates `anim.distance` from speed so walk cycles and wheels do not
slide. Sockets: `light` places the prefab's point light, `muzzle` is where `e.shoot` spawns.

**Defaults that make a game work with no handlers.** Tags carry rules: `player` gets health 3,
lives 3, respawn at the last checkpoint; `pickup`/`coin` are collected on touch (+1 score or
`value`, sparkle, sfx); `goal` wins (or asks to collect all pickups first with
`rules({collectAll})`); `checkpoint` saves the respawn point; `hazard`/`enemy`/`bullet` damage the
player with knockback, hit flash, hitstop and shake; jumping on an enemy kills it (stomp); falling
below `killY` (lowest static -12) costs a life. A game handler for the same tag pair replaces the
built-in rule, and `g.rules({...: false})` turns any of them off. Bodies default sensibly: a
`control` makes a controller, an `ai` makes a kinematic mover, sensor tags make sensors, a shaped
prefab without either is static, decorations (`g.scatter`, the world backdrop) have no body.

**Forgiving inputs.** Vectors accept `[x, y, z]`, `[x, z]`, `{x, y, z}`, a number or an entity;
colours accept the engine names, all CSS names, `#hex`, `0xRRGGBB` numbers and 0..1 or 0..255
triples; rotations accept a yaw in degrees, `[pitch, yaw, roll]` or a quaternion. Every options
object is checked and unknown keys fail with "unknown option 'colr'. Did you mean 'color'?". `g`,
entities, `g.ui` and `g.camera` are guarded by a Proxy on the prototype chain, so `g.spwan` throws
with a did-you-mean instead of being `undefined`.

**Game API (Rust, for CLI, playtester and MCP).** `Game::load(src, seed)`, `load_path(path,
&LoadOptions)`, `load_with(src, &LoadOptions)`, `load_path_lenient` (always returns a game; a
load error shows in the error overlay and hot reload fixes it). `LoadOptions { seed, tunables,
overrides, skip_title, file_name, step_budget_ms, load_budget_ms }`. Per step: `step(&Input) ->
Result<(), ScriptError>` (errors are sticky until reload). Reads: `frame()`, `status()`,
`observe()` (`Observation { status, player, camera_follow, camera_yaw, camera_mode, entities:
Vec<EntityObs>, events }`, `EntityObs` has `pos` (origin), `center` and `half_extents` (world
collider box), `vel`, `yaw`, `tags`, `body`, `controller`, `ai`, `grounded`, `health`, `line`),
`entities(tag)`, `player()`, `controller_state()`, `events()`, `metrics()`, `tunables()`,
`goal_text()`, `title()`, `warnings()`, `logs()`/`take_logs()`, `bot_hints()`, `has_bot()`,
`bot_input()`, `track()`, `input_for_world_dir(dir)`, `set_viewport(w, h)` (pointer is
normalised 0..1 from the top left), `take_new_meshes()`, `all_meshes()`, `take_audio()`,
`restart()`, `reload(src)`, `reload_from_disk()`, `eval(js)`.

**Scene filling.** `g.world({ground})` adds a ring of distant mountains and clouds
(`backdrop: "hills" | "desert" | "snow" | false`). `g.scatter(names, {count, area | radius,
avoid, clear, scale, seed, tag})` places visual-only props, snapped to the ground, away from
bodies, AI, the player, the spawn point and the track unless `avoid` says otherwise; returns the
entities (tag `decor`, left out of observations).

**Native player.** `playset run game.js [--seed N] [--size WxH] [--title] [--mute] [--frames N
--shot out.png]`: winit window, renderer on the window surface, fixed 60 Hz with an accumulator
(at most 5 steps per frame), WASD/arrows move, Space jump, left mouse/J fire, E/F/right mouse
action, Shift alt, Esc/P pause, mouse position is the pointer and aim; F12 saves a screenshot, F5
reloads, the file is polled for changes every 0.4 s and hot-reloads. Audio goes to the device
when built with the `audio-device` feature. No gamepad yet.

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
(owner writes)

### Packaging and numbers
(owner writes)
