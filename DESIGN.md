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

The agent cannot watch a game. It gets three things instead: a playtest report that says with
numbers why the game is unbeatable, boring or broken and what value to change; images (single
shots, several angles, contact sheets of clips) it can look at; and an MCP server that wraps both.
Ledge and voxyard showed what works: a verdict with coordinates and numbers, fixes computed by
re-running with changed parameters, every tool returning the check result, inline PNGs.

#### Pieces

| where | what |
|---|---|
| `playset-playtest::sim` | `Sim` trait (step with `Input`, observe, script bot) and `Obs`, the playtester's own view of a step: status, entities with tags, positions, sizes, body kinds, controllers, and the step's events. `GameSim` adapts `playset_script::Game`; tests use a small mock world. |
| `playset-playtest::world` | static facts read once after load: surfaces (tops of static colliders), obstacle grid, track centreline, player capabilities, pickups, goals, enemies, interactables, build spots. |
| `playset-playtest::bots` | one bot per controller type plus the explorer and the game's own `g.bot`. Bots only return `Input`. |
| `playset-playtest::run` | one headless run (seed, bot, skill, tunables, physics overrides) and the per-run trace summary; the thread pool that runs many. |
| `playset-playtest::analyse` | turns run summaries into findings with numbers. |
| `playset-playtest::fix` | sweeps tunables and physics overrides, re-runs, states the value that works. |
| `playset-playtest::report` | the text report (one glance, `ledge check` style) and `--json`. |
| `playset-playtest::check` | static source checks (names, did-you-mean) and the short dynamic run. |
| `playset-playtest::media` | PNG, GIF (own quantiser and LZW), contact sheet with timestamps, frame statistics, WAV. |
| `playset/src/{check,playtest,shot,clip,mcp}.rs` | CLI commands and the MCP server; rendering through `playset-render` offscreen, audio through `playset-audio`. |

#### Runs

A run is a pure function of (game source, seed, bot, skill, tunables, overrides). The runner
loads a fresh `Game` per run inside a worker thread (QuickJS runtimes are not shared), steps it
at 60 Hz with no rendering, and stops at a win, a loss, a script error, a NaN, or the time limit
(default 120 s of game time). Workers pull jobs from an atomic counter; results are sorted by job
index so the report does not depend on thread timing. A default playtest is 8 seeds x 3 skills
for the main bot, plus 4 explorer runs, plus 4 runs of `g.bot` when the game defines one.

Each run records a compact trace rather than every frame: player position every 0.25 s, every
event with its time, score over time, entity counts per tag every second, pickups taken, the
furthest progress, stretches with no score or event, stuck spells, falls, damage, the closest any
enemy came, per-step wall time, and the first NaN.

#### Skill

Skill is how a person differs, not a cheat setting. Every bot sees the world through a delay line
of observations (reaction time: novice 250 ms, good 130 ms, expert 50 ms) and adds noise to what
it does: aim error (novice 10 degrees, good 4, expert 1), racing line wander (an Ornstein-Uhlenbeck
offset of 1.2 m, 0.5 m, 0.1 m), jump timing error (novice up to 6 frames early or late), and
hesitation (novice sometimes lets go of the stick for a moment). The seed drives the noise.

#### Bots

- Platformer: the surfaces are the top faces of static colliders. Jump links between surfaces come
  from the player's measured capabilities (jump height, run speed, gravity): a link exists when the
  height difference is under the jump height and the horizontal gap is under the ballistic reach
  for that height difference, with a 10 % margin. A* over surfaces to the next target (nearest
  reachable pickup, then the goal); the bot runs to the take-off point, jumps toward the landing
  point and steers in the air. A target it cannot reach for 8 s is given up and recorded.
- Kart: pure pursuit on the track centreline (from `Game::track()`, else checkpoints in order).
  Look-ahead grows with speed; target speed for the curvature ahead comes from the kart's minimum
  turning radius, so it brakes before a corner it cannot take flat out, and drifts when the
  corner radius is under 1.5 times that radius.
- Marble: waypoints from the surface path, steered with a velocity controller (desired velocity
  toward the waypoint, capped by the distance to the next edge, minus current velocity).
- Twin-stick: moves by weighted repulsion from enemies and walls (kiting) and attraction to
  pickups when nothing is close, aims at the nearest enemy with lead, fires when the aim error is
  small.
- Top-down interact: grid A* over the obstacle footprint to each interactable (tags `interact`,
  `npc`, `switch`, `lever`, `chest`, `door`, `key`), presses action in range, then goes to the goal.
- Pointer: projects build spots and targets through the game camera and clicks them (tower
  defense, clickers), with click error and a click rate per skill.
- Explorer: random held directions and buttons biased toward the least visited cells; finds
  crashes, NaNs, stuck spots and falls out of the world.
- Script: `g.bot(obs)` from the game, run at scale with the same delay and noise.

The main bot is chosen from the player's controller; `--bot` overrides it.

#### Findings

Each finding has a severity (error, warning, info), a code, a message with coordinates and
numbers, the evidence (which runs, seeds, skills) and a fix. Codes: `script_error`, `nan`,
`no_player`, `no_goal`, `unbeatable`, `too_hard`, `too_easy`, `unreachable`, `never_taken`,
`stuck`, `fell_out`, `loss_cluster`, `boring`, `idle`, `difficulty_spike`, `enemies_never_reach`,
`impossible_corner`, `entity_leak`, `slow_step`, plus the static `check` codes.

Fixes are computed where possible. A tunable declared with `g.tune` is swept over its range
(coarse grid, then bisection) with novice and expert runs, and the report names the value that
puts novice in 40-80 % and expert at 90 % or more. For an unreachable target the run is repeated
with larger physics overrides (jump height, speed), bisected, and the report says the smallest
value at which a bot actually takes it. Otherwise the fix names the entity, its spawn line and
the geometric change (for example "lower it by 1.5 m").

#### Media

Shots render one `Frame` offscreen after N steps driven by a bot or given inputs; `--angle`
replaces the game camera by a framing computed from the scene bounds (top, side, front, three
quarter, or several at once). Clips capture every few steps; the GIF encoder builds one global
palette for the whole clip (median cut over pixels sampled from all frames, then a few k-means
passes in a perceptual colour space), maps pixels through a 32x32x32 cache with ordered
dithering (stable between frames, unlike error diffusion), and writes only the changed rectangle
of each frame, with unchanged pixels transparent. MP4 goes through `ffmpeg` when it exists, with
the game's audio rendered offline by `playset-audio` into a WAV. Every clip also writes a contact
sheet PNG (3x2 frames with timestamps), because agents see images, not video.

#### MCP

JSON-RPC 2.0 over stdio, protocol versions 2025-11-25, 2025-06-18, 2025-03-26 and 2024-11-05.
Tools take a game path; the agent writes files with its own tools. Every tool returns text first
(the report), structured JSON second, and images inline as base64 PNG.

| Tool | Does |
|---|---|
| `guide` | AGENTS.md found next to the game, the working directory or the binary (or `PLAYSET_GUIDE`); otherwise a short built-in guide generated from the prelude's API and the engine's name lists |
| `new_game` | writes one of six starters (platformer, kart, marble, twinstick, topdown, pointer); refuses to overwrite unless asked |
| `check` | static names check, load, spawn checks, 5 s of bot play, plus one rendered frame at 1 s: nearly black, blown out, mostly sky (frame with and without instances differ on under 15 % of pixels), player off screen; returns the frame |
| `playtest` | the full playtester; `set` takes g.tune names or physics override keys |
| `screenshot` | bot plays to `at`, then the game camera or computed angles (overview, top, side, front, player, all = 2x2); saved under `.playset/` next to the game |
| `clip` | GIF or MP4 plus a 3x2 contact sheet returned inline, and how much the picture moves per frame |
| `export_web` | runs `playset export` (web agent's command) and relays its output |
| `api_search` | matches g.* and entity methods parsed from the prelude, name lists and AGENTS.md lines; "did you mean" on no match |
| `run_steps` | exact inputs (`W60 WJ20 .30`), player position every 0.5 s, events, logs, script errors, optional final frame |

Tool panics are caught and returned as `isError` results so one bad game never kills the session.
The CLI commands share `drive.rs`: one bot driver (same bots as the playtester at expert skill, or
the game's own `g.bot`), one offscreen view, the camera angle framing and argument parsing.

The playtester reads geometry from `EntityObs.center` (collider centre) and `half_extents`; `pos`
is the entity origin (feet for characters), which is what JS sees as `e.pos`.

### Web runtime and export
(owner writes)

### Packaging and numbers
(owner writes)
