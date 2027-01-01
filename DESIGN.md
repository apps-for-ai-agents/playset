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

| crate | what |
|---|---|
| `playset-scene` | seam types shared by everyone: `Vertex`, `MeshData`, `Instance`, `Camera`, `Environment` (+ presets, named colors), `PointLight`, `Particle`, `HudItem`, `Frame`, `Input`, `AudioCmd` |
| `playset-core` | the world: entities, tags, transforms, prefab spawning, physics wiring, controllers, AI behaviours, events, timers, tweens, camera rigs, juice, HUD list, game status; the op table scripts call; produces `Frame` and `AudioCmd`s |
| `playset-script` | native script host (QuickJS via rquickjs), `prelude.js` (the JS API, shared with the web), `Game` = core + script, the thing the CLI, playtester and MCP use |
| `playset-physics` | rapier3d wrapper, character/kart/marble/twin-stick/flyer controllers, contacts, ray and overlap queries |
| `playset-mesh` | procedural low-poly meshes and prefabs (nature, props, buildings, characters, vehicles, game pieces), composite models, tracks, terrain, part animation rigs |
| `playset-render` | wgpu renderer: lighting, shadows, sky, fog, water, bloom, AO, tone mapping, outlines, particles, HUD text; targets offscreen, a native window and a web canvas (WebGPU or WebGL2) |
| `playset-fx` | particle simulation and particle presets (explosion, dust, sparkle, smoke, confetti, splash, fire, trail...) |
| `playset-audio` | synth sfx presets, generative music, mixer, native output (feature `device`), offline WAV render |
| `playset-playtest` | headless bots per controller type, tunable sweeps, analysers, reports with numbers and fixes |
| `playset-web` | wasm-bindgen runtime: core + renderer + audio in the browser, browser JS runs the game file against the same op table, input, single-file HTML export |
| `playset` | the CLI binary: `run`, `check`, `playtest`, `shot`, `clip`, `export`, `site`, `new`, `mcp` |

Dependencies point one way: `scene` <- `mesh`, `physics`, `fx`, `render`, `audio` <- `core` <-
`script` <- `playtest` <- `playset`; `web` uses `core`, `render`, `audio`, `mesh`, `fx`, never
`script` (the browser runs the game file itself).

## Seams

The types in `playset-scene` and each crate's public functions are the contract between crates.
Adding to a crate's public API is cheap; changing or removing an item other crates use is a
deliberate, cross-crate change.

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

## Script API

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
  (title, playing, over) with a default title card and end card. The end card shows the message
  and, unless the player finished a race (whose message already has the finish time), the score
  and the time (`race_end_card_shows_one_time`).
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
entities (tag `decor`, left out of observations). Scatter never puts props under water.

**Terrain.** `g.world({terrain: "island" | "hills" | "flat"})` builds a heightfield (value-noise
fBm; island: a shoreline at about 0.4 of the size with beaches, central hills and a sea floor,
water level 0) as one flat-shaded mesh coloured by height (rock, wet sand, sand, grass) and a
static heightfield collider tagged `ground`. Size is at least 480 m on an island, grid resolution
size/3 clamped to 64..200. `terrain_height(x, z)` interpolates the triangles the collider uses.
The interface (style, size, water, paths flattened into it) is meant to map onto a richer terrain
generator later.

**Tracks and races.** `g.track()` on an island rings the island at about 0.78 of its radius
(wobbled by two sines, pulled in or out to stay 1.3-7 m above water), smooths the height along the
centreline (moving average over 21 points, at least 0.9 m above water) and flattens the terrain
under a corridor half a road wide plus 2.4 m, with a 9 m falloff. Road (9.5 m by default, colour
#6b6966), curbs, 0.42 m visual barriers with an invisible 1.3 m collider tagged `wall` (the kart is
a 0.5 m sphere and rolls over anything lower than its centre; the camera ignores the invisible
collider), a 3.4 m dirt verge, checkered start line, a grid of 8 slots and the centreline are kept
for the race. `decor` (default 1) walks the centreline every 2.4 m / density and puts small props
(bush, grass, flowers, rocks, tyres, cones, signs) 0.4-9 m past the barriers and tall ones
(palms or trees, the odd house or hut facing the road) further out, skipping water and other parts
of the track, so near objects stream past at speed. Land worlds default to the `golden` sky (low
warm sun, cool ambient, warm fog, saturation 1.0), which core defines on top of the scene presets. `g.race({laps, rivals, kart, colors,
skill, countdown, win, grid, music})` (rival skill defaults to a spread from 0.76 to 0.9) spawns AI karts and the player kart on the grid, freezes
driving until GO (3-2-1 banners and sfx), tracks every racer by the nearest centreline point in a
window around the last one, counts laps by sectors (all sectors must be visited), keeps places,
lap and best times, respawns karts that fall into water, below killY or more than three road
widths off the road at their last good point, and ends the game with win or lose by place.
AI drives with look-ahead on the centreline, a lane offset per kart, overtaking (lane shift when a
kart is within 9 m ahead), reverse for 0.9 s when stuck, corner braking by curvature and a
rubber band (`Core::rival_pace`): pace = 1 - ease + catch-up, multiplied into the rival's `skill`,
so an explicit skill keeps its meaning; it never acts on the player's kart. ease = min(12%,
0.6% x metres of lead) x pads, where pads is 1 when the race has boost pads (`g.race({boosts})` or
`g.track({boosts})`) and 0 when it has none. catch-up = min(4%, 0.8 x (lap fraction behind - 0.06)),
with or without pads. `rubberBand: true` sets pads to 1 on any track; `rubberBand: false` removes both
terms. A kart still behind the start line on lap 1 counts as minus one lap, so a rival that has
crossed reads as ahead and not almost a lap behind.

The pads decide because they, not the track's width, are what makes a novice lose: the kart starter
and the old island race run on the same ring (947 m, 9.5 m wide), and with no easing the novice wins
6 of 32 on the first (4 pads) and 19 on the second (none). No rule of lead and width can tell them
apart; among lead-only shapes tried (dead zone, lower slope, lower cap) each one that lifted the
starter to 13 or more left the old island at 29 or more. Playtest racing line, seeds 1-32,
novice / good / expert wins, easing on every track (0726a76) and now: kart starter 17/32/32 and
17/32/32, old island race 30/32/32 and 19/32/32, gallery island-kart (bean, 731 m, 11 m, 5 pads)
17/32/32 and 17/32/32, `examples/kart` (579 m, no pads) 32/32/32 and 28/32/32, `race_fair`
(331 m, no pads) 29/32/32 and 24/28/32. Novice wins on seeds 33-64 and 65-96: starter 15 and 14,
old island 21 and 20, gallery island-kart 19 and 21. The expert's median margin over the first rival
is 2.4 to 7.7 s. `Game::bot_input()` falls back to the same driver for the
player's kart, so the playtester can race without a `g.bot`. Kart juice uses render's presets every step: `drift_sparks`
from both rear wheels in the drift tier colour, `boost_flame` from two exhausts while boosting,
`speed_lines` at the camera for the player above 85% of top speed or while boosting, `dirt` past
the curb, `exhaust` puffs at idle; plus a boost burst with shake and sfx, skid marks, an engine
loop pitched by speed and a skid loop. The kart chase camera sits 3.6 m back and 1.6 m up, FOV 58
plus up to 9 with speed and a 9 degree boost kick (in 0.15 s, out 0.5 s); the eye and look goals
are led by velocity times the filter lag, so the camera does not drift back at speed.

**Boost pads** (core `boost.rs`). `g.race({ boosts: 6 })` or `g.track({ boosts: [0.2, 0.55] })`
(a count spreads pads at lap fractions 0.1 to 0.96; a list gives the fractions; `true` means 6).
Each pad goes on the centreline at the straightest index within a window around its spot, turned
along the tangent and pitched with the track: a 6 m blue plate with cyan rims and three gold
chevrons whose emissive pulses down the pad (0.7 to 2.7, staggered), on a thin static box
with `Surface::Boost`. Any kart that drives over one starts a 0.9 s boost: flames, the boost
burst, a whoosh for the player and the chase camera's FOV kick. Pads are not in `examples/kart`:
on the oval the rivals ride every centreline pad and the expert bot fell from 8/8 to 0/8.
The kart driver wears a helmet in the kart colour lifted 12% toward white (or `helmet`), with a
dark glossy visor band, a white centre ridge and two pinstripes that run from the forehead over
the top to the back, so the head reads as a racer from the chase camera (2552 triangles).

**Sizes and spin.** `size` is the size in metres for every prefab (per axis divided by the
model's rest bounds; one number sets the longest side). The ramp primitive from assets rises
toward -Z; core turns it so it rises along +Z, and `scale` on a ramp means metres like `size`. `spin` and `bob` are visual for static and sensor
entities; on kinematic bodies core moves the body to the same pose each step, so spinning bars
push players.

**AI ground snap.** Walking AI snaps its feet to the ground under its next position, but only
onto static bodies and climbing at most 0.6 m per step. It used to snap onto the player standing
next to it, which moved the kinematic body up by a capsule height in one step and launched the
player at over 100 m/s.

**Marble feel.** On the ground the marble controller adds three impulses to the rolling torque:
grip (14 m/s²) removes sideways velocity relative to the input direction while the input points
forward of the motion, so turns bite; counter-brake (20 m/s², above 2 m/s) pushes against motion
when the input opposes it; overspeed drag removes 3 per second of the speed above `max_speed`, so
slopes stop accelerating the marble. In the air, steering rotates the velocity toward the input
at up to 3 m/s². When a contact on the side opposes the input (a rail or a wall), grip and
counter-brake are skipped, the drive torque drops by up to 85% so the marble does not climb the
wall by spin, and a slide impulse along the wall replaces them. The follow camera on a marble
turns behind the motion at 2.4 times the usual rate and looks up to 6 m ahead along the
velocity. Measured with `playset playtest`: sky-marble novice 6/8 (11/16), expert 8/8 (16/16);
the marble starter novice 7/8, expert 8/8.

**Touch.** Touches are pairs where one side moves (controller, AI, dynamic or kinematic body,
projectile) and the other is anything with a body that is a sensor or carries a tag; scenery
(track, walls, terrain, scatter decor) is excluded. Physics contact starts and stops are merged
with box overlap (OBB test, 0.06 m padding on movers, 0.1 m on tagged static bodies), so standing
on or walking into a tagged static block fires `onTouch`.

**HUD units.** Spine lays out HUD items in pixels at 720p and multiplies sizes and offsets by 1.5
in the frame, because the renderer's reference height is 1080.

**Camera arm and falls.** Follow, chase and topdown rigs cast five rays from a pivot on the
target's upper body to the eye and four points 0.35 m around it, against static bodies only. Trees,
plants, pickups, decor, the player and anything under 1.1 m half size are ignored. The arm snaps in
to 0.4 m in front of the hit and eases out at rate 2.2/s. While the target stands on ground the
eye stays at least 0.6 m above its feet. The follow rig looks 0.45 of its distance ahead of the
player, so the horizon sits near the top quarter of the frame. When a controlled target falls
faster than 3 m/s and is 1.5 m below its last footing, the eye holds still and the look follows
down to 2.5 m below that footing. The player dies at `killY`, or 14 m below its last footing with
nothing within 200 m beneath; respawn waits 0.55 s, fades out over 0.3 s and in over 0.4 s, and
the camera snaps to the new spot.

**Shots and small targets.** A projectile against an entity with health on the other side (player
shots against non-players, enemy shots against the player, ownerless shots against anything) is
tested with its swept box, from where it was one step ago to where it is, against the target's
footprint and a vertical span stretched to at least `SHOT_REACH` = 2 m (`lo = min(lo, hi - 2)`,
`hi = max(hi, lo + 2)`). Other pairs keep the oriented box test. The twinstick robot's muzzle sits
about 1.05 m up while firing, above the 0.68 m top of a size-1 slime, so shots flew over it: in
the twinstick starter with size 1 slimes the expert bot won 0/8, and with size 0.6 it won 1/8.
With the span they win 8/8 at every skill. `crates/playset-script/tests/shots.rs` fires at size
0.6, 1 and 1.5 slimes straight ahead (each must die) and 2.2 m to the side (each must live).

**Topdown never turns.** The topdown rig keeps the yaw it starts with (the player's facing at
load, or the previous camera's yaw) and moves the eye by the same offset as the look point, so
it pans with the target and never rotates, whatever the player aims at. Before, the yaw was read
back from the lagging eye each frame and drifted by up to 33 degrees while a twinstick player
strafed. Defaults: twinstick 5.6 m back and 8 m up (55 degrees down, 9.8 m away), other topdown
controllers 6 m back and 7.7 m up (52 degrees), so walls and characters show their sides and the
hero passes the far-view framing goal. A call that gives only one of `distance` or `height` takes
the other from the earlier pair (8 / 11.5 twinstick, 7 / 9 otherwise), so games that set one
number keep the framing they were built with.
The default lens is 30 degrees with the eye moved 1.546 times farther along the same arm, so the
player keeps its size on screen while vertical edges lean less toward the bottom of the frame: at
pixel (1180, 300) of 1280x720 a topdown pillar leans 26 degrees instead of 36 (28.5 instead of 39
for twinstick). `fov` in `g.camera.topdown` turns the extra distance off.

**Spring arm.** Follow, chase and topdown cameras keep the eye out of geometry in four steps
(`camera.rs`). The arm runs from a head point (target centre plus 1.5 times the half height,
0.4 to 1.6 m) to the eye. A cone of five rays (centre and 0.4 m / 0.35 m offsets at the far end,
all hits per ray) finds the first static, non-see-through collider wider than 0.9 m; lamp posts
and fences are thinner and stay in view. When the free length is under 80 percent of the arm,
the arm tries pitches 10 to 80 degrees higher and lifts to the first one that is clear (up at
damp 9, back down at damp 2), so a wall behind the player makes the camera rise over the head
instead of creeping into it. If the current pitch is blocked while a higher one is clear, the
lift jumps there in one step: on the twinstick starter a bounce at the south wall used to let the
lift sag, the arm snapped to the 1.7 m floor and took a second to come back; now the eye stays
12.7 m away (`twinstick_camera_rises_over_the_arena_wall`). The arm never gets shorter than 1.7 m from the head. A 0.3 m sphere
(three times the near plane) at the eye is checked with `overlap_shape`; inside a solid
collider the eye steps in 0.25 m toward the floor, then tries higher pitches, and if all fail it
stays and the collider fades. Three things get `cam_fade`, which `frame.rs` turns into the
`FADE` flag and a coverage of 1 - 0.75 x fade (fades in at damp 10, out at 4). A faded mesh stays
in the opaque pass and keeps its shadow; the prepass and the main pass both discard the pixels
whose 4x4 Bayer rank is above that coverage, so at full fade one pixel in four is drawn in a
regular screen-door grid. It reads as see-through on purpose, and unlike alpha blending it never
stacks the inner faces of a tree into a pale ghost (`faded_occluders_dither_over_what_is_behind`
checks that 16 of 64 pixels are drawn). Faded: colliders on the line from the eye to the head and
body centre; any visual whose box comes within 0.35 m of the eye; and any mesh whose triangles
cross one of nine sight lines from the eye to a 3 x 3 grid over the player (`scenery`). The mesh
test is what catches foliage, which is mostly outside its collider or has none. The player,
enemies, pickups, anything with a controller, AI or velocity, terrain and track meshes, visuals
over 30 m and flat ones under 0.35 m never fade. A floating island never fades as a whole: its
decoration (tree, bushes, rocks) is a separate mesh part named `decor`, and only that part is
tested and faded. A faded root entity whose box holds the eye, or comes within 1.5 m of it, or
whose centre is closer than 1.25 times its half-diagonal (`frame::fills_view`), is left out of
the frame instead: a checkpoint banner the marble rolls under used to fill the whole view with the
one-in-four screen door, and hiding it shows the track (`a_faded_banner_over_the_camera_is_hidden_but_a_far_tree_still_dithers`).
Measured on the fox-islands gallery game over 272 respawn views (16 yaws, 17
spots), mean visible share of the fox went from 76.5 % to 97.1 % and views with under half of it
visible from 58 to 0; what still covers it is mostly gems. In a forest of 186 trees at most 2
fade at once at camera distances 7, 22 and 40, and the whole camera update takes 0.12 ms. While the arm is squeezed, the look point slides toward the player's head, so the
player stays centred under a lifted camera. Follow cameras on a `topdown` or `twinstick` player
default to `turn: false` with the topdown rig's rigid pan and a 0.12 s look-ahead: walking
backwards toward the camera no longer swings it around into the wall behind. `turn: true`
brings the turning back. Measured on a lantern-village test game (`headless` with
`CAMCHECK=1`, 11 walks of 40 s): before, 4 walks put the eye inside a barn or a market stall (10 to
295 frames, the dark-brown screen) and 5 walks came within 0.25 m of the head; after, 0 frames
inside and the closest is 1.70 m. `crates/playset-script/tests/camera.rs` walks a topdown hero
around a stall, barn, house, lamps and a pine and asserts the same plus a yaw drift under 5 degrees.

**The topdown rig never shortens.** A camera 10 to 15 m up that is pulled into the head shows only
the back of the hero's head, so `RigKind::TopDown` keeps the full arm and lets the scenery in the
way fade. It still lifts, but by at most 20 degrees and only when that clears the arm (low walls).
An eye inside a solid first tries higher pitches at full length, then comes in to no less than 0.6
of the arm. Follow, chase and the other rigs are unchanged. On the lantern-village bot runs the
shortest eye distance went from 0.12 of the full arm to 0.95, and frames under 0.6 from 1.11 % to 0;
on skeleton-siege from 0.057 to 0.96 and from 0.03 % to 0.

**Melee.** `weapon` on a spawn gives an entity a `Weapon` (core `melee.rs`); a `topdown` player
swings on Space or click (topdown has no jump, so Space was free; E stays the script action key),
and any armed entity swings from `e.swing()`. A swing lasts 0.3 s and sets `e.action` 0 to 1,
which drives the biped `arm_r` slash in the rig. At 55 percent it strikes once: every entity with
health on the other side (player against the rest), within `reach` plus its own footprint
radius and inside the arc (120 degrees, or anything already overlapping), takes `damage`, a hit
puff and the usual damage flash and sound; a hit adds a 0.06 s hit-stop. Knockback goes through
physics for bodies and through a decaying `knock` velocity for AI movers, which stops at static
walls. Between 30 and 70 percent a trail of soft particles sweeps the arc from the right side to
the left at chest height, so the swing reads from the topdown camera where the blade itself is
hidden behind the body. Defaults: sword 1 damage, 1.6 m, 0.38 s; axe, club and hammer 2 damage
and heavier knockback; spear and staff 2.2 m; dagger 1.2 m and 0.22 s.

**Biped slash.** The rig's `arm_r` used to pitch about X for `action`. The knight holds its
blade sideways, so that motion spun the blade about its own length and was invisible from above.
The slash now keys (pitch, yaw, roll) through a wind-up out to the right (-20, -40, -30) at 0.3,
across the front (-55, 40, -10) at 0.5 and a follow-through to the left (-30, 110, 0) at 0.68,
then back to rest. A sideways blade (knight) and a forward blade (skeleton) both sweep about 150
degrees horizontally with it.

**Chasers touch.** A chaser used to stop at the sum of both entities' largest horizontal half
extents. A skeleton's sword arm made that 1.4 m, so skeletons stopped 0.7 m short of a knight and
never hurt it. It now uses each box's extent along the line between them, so chasers reach
contact and the touch rule applies damage. `tests/melee.rs` checks both.

**Flyer starter.** `starters/flyer.js` is a ring run over the island terrain: nine gold rings and
a lime finish ring 40 m apart along a gentle sine course, a chime that rises in pitch per ring, a
50 s countdown. `tests/flyer.rs` flies it with a simple autopilot and needs all nine rings and
the win, with and without boost (29.5 s and 28.1 s).

**Default look.** With no `sky`, worlds use `golden`: sun 16 degrees up, front-right of +Z, warm
key, cool hemisphere fill. `day`, `overcast` and `dawn` are retuned in core (clear blue zenith,
cream horizon, warm sun); other names fall back to the scene presets. `ground: false` sets the
below-horizon colour to a sky blue scaled by the horizon's brightness, fog to the horizon colour
at 0.45 of the preset density, and puts a layer of about 70 clouds 11 m under the lowest solid.
The flat ground is a jittered triangle grid coloured by two noise layers and a per-facet jitter.
At load, unless the game scattered decor itself or set `decor: false`, the play space (bounds of
all bodies, controllers, AI and tagged entities) gets ground cover inside, bushes, rocks and stumps
2.5 to 11 m out and trees 11 to 34 m out, with sets for grass, sand and snow. Colour names
`stone`, `slate`, `rock`, `grass` and `dirt` map to light toy tones (stone #cdbfa6, slate #9aa6b2).
A static `block`/`box` with no colour, at least 1.2 m wide and deep and no taller than wide, gets
a grass-topped mesh: grass top and upper band, warm stone sides, earth underside.

**Native player.** `playset run game.js [--seed N] [--size WxH] [--title] [--mute] [--frames N
--shot out.png]`: winit window, renderer on the window surface, fixed 60 Hz with an accumulator
(at most 5 steps per frame), WASD/arrows move, Space jump, left mouse/J fire, E/F/right mouse
action, Shift alt, Esc/P pause, mouse position is the pointer and aim; F12 saves a screenshot, F5
reloads, the file is polled for changes every 0.4 s and hot-reloads. Audio goes to the device
when built with the `audio-device` feature. No gamepad yet.

### Physics and controllers

`playset-physics` wraps rapier3d 0.36 (feature `enhanced-determinism`) in `PhysicsWorld`. Core
owns one per game and calls `step(1/60)` once per simulation step; the call returns that step's
contact events. Controllers are part of the physics world, so core only feeds `ControlInput` with
`drive(id, input)` and reads `pose`, `velocity` and `controller_state`.

#### Conventions

- Metres, seconds, kilograms. +Y is up, gravity defaults to 9.81. A model faces +Z; yaw is
  `atan2(x, z)` (`yaw_of`, `yaw_dir`), so turning right lowers yaw.
- `pose()` of a body with a walking or driving controller is its base point (feet, the kart's
  wheels on the ground), so core places the model without knowing the collider. Marble and flyer
  return their centre. A kinematic `set_pose` closer than 3 m to the old pose becomes a smooth
  kinematic move (it pushes things and carries riders); a longer one teleports.
- `ControlInput.move_dir`: platformer, marble, twin-stick and top-down read a world-space XZ
  direction that is already camera-relative; `stick_to_move(ctrl, stick, camera_yaw)` makes it
  from a stick. The kart reads it raw: x steers (+ is right), z is throttle (negative brakes,
  then reverses). The flyer: x turns, y climbs. `jump` gives the press, `jump || jump_held` the
  hold. `alt` dashes (platformer, twin-stick), hops and drifts like jump (kart) or brakes
  (flyer); `jump` boosts the flyer.
- Body ids are small integers in BTreeMaps and every loop over bodies runs in id order, so the
  same inputs give bit-identical poses (test `deterministic`: platformer, kart, marble and 30
  stacked boxes for 600 steps). Native against wasm rests on rapier's enhanced determinism and is
  not tested yet.

#### Bodies, shapes, groups, events, queries

- Kinds: static, dynamic, kinematic, sensor. Shapes: box, sphere, capsule, cylinder, cone,
  convex hull, trimesh, heightfield, and a new `Compound` of primitives. `trimesh_from_mesh` and
  `convex_from_mesh` take a `MeshData`; `heightfield_from_fn(rows, cols, size, f)` samples a
  function. Trimeshes fix internal edges two-sided, so balls and karts cross triangle seams
  without bumps and level meshes work whichever way their triangles wind.
- Groups: world, player, enemy, projectile, pickup, trigger. Filters are symmetric:

  | group | collides with |
  |---|---|
  | world, player | everything |
  | enemy | world, player, enemy, projectile, trigger |
  | projectile | world, player, enemy |
  | pickup | world, player |
  | trigger | world, player, enemy |

- Events: `Started { a, b, impulse, point }` and `Stopped`. `impulse` is the pair's total solver
  impulse in the step the contact starts (0 for sensors); `point` is the deepest contact point.
  Sensors report dynamic, kinematic and controller bodies, never the static world. The platformer
  moves itself, so its touches come from an overlap test with a capsule 5 cm larger, with the
  closing speed times mass as impulse; each touch gives exactly one `Started` and one `Stopped`.
- Queries: `raycast` (skips sensors), `raycast_filtered` (group mask, sensors optional),
  `raycast_all`, `shape_cast`, `sphere_cast`, `overlap_sphere` (includes sensors and live
  projectiles), `overlap_shape`, `ground_height`. Bodies added or moved this step are visible to
  queries at once (they are tested one by one until the next step rebuilds the tree), so a script
  can spawn and raycast in the same tick.
- Impulses (also at a point), forces, torque impulses, velocities, `knockback(id, vel)` (works on
  controllers), `explode(center, radius, impulse)` with falloff. Joints: hinge (limits, motor),
  fixed, rope, spring; `b: None` fixes the joint to the world.

#### Projectiles

Projectiles are not rapier bodies. Each step a projectile sweeps from its old to its new position
with a ray (radius 0) or a sphere cast, so nothing tunnels at any speed: 20 bullets at 400 to
1100 m/s all hit a 5 cm wall (test). The owner is ignored; `gravity_scale` gives arcs;
`bounces` reflects with `restitution` (grenades). A hit pushes a dynamic target by mass times
velocity and emits `Started { a: projectile, b: target }`; dead ids appear in `expired()`.

#### Platformer

Own collide-and-slide on a kinematic capsule, not rapier's character controller. The apex must
equal `jump_height` exactly, because agents build levels from that number; box edges must count
as ground (rapier's controller slides off corners); and step-up, ground snap, slope limit,
platform carry with rotation and box pushing all need exact numbers that `capabilities()` can
measure. The move runs after the rapier step, so it sees this step's platform poses with no lag.

Per step: the horizontal velocity turns toward the stick at 15 rad/s and its speed approaches the
target (reversing by more than 120 degrees skids); in the air it approaches the target as a vector
with `air_control` times the ground acceleration and keeps speed above run speed. Vertical
velocity is integrated exactly under constant gravity, and the step where it crosses zero is split
at the apex. Then the capsule slides along up to four planes, tries to step up on walls (lift,
forward, drop), snaps down to ground within 0.4 m when it was grounded and not rising, and
depenetrates. A short ray at each hit point refines corner normals, so ledges read as floor.

Defaults: `speed` 7, `jump_height` 2.2, `air_control` 0.65.

| tuning | value | why |
|---|---|---|
| time to apex | 0.36 s x sqrt(h / 2.2) | a Mario or Celeste rise; small hops stay quick |
| rise gravity, jump speed | 2h/t^2 = 34 m/s^2, 2h/t = 12.2 m/s | follow from height and time |
| fall gravity | x1.65 | snappy fall, air time 0.63 s |
| jump cut | x3 gravity while rising with jump released | tap 0.87 m, hold 2.20 m |
| max fall speed | 32 m/s | |
| run | 0 to 7 m/s in 0.13 s, stop in 0.08 s, skid 0.06 s | instant but not weightless |
| coyote, buffer | 0.10 s, 0.12 s | forgiving at edges and landings |
| step, slope, snap | 0.35 m, 46 degrees, 0.4 m | stairs and 45-degree ramps work, 50 slides |
| capsule | radius 0.35, height 1.7 | |
| push | velocity x min(mass, 40 kg) | crates slide, heavy things barely move |
| `double_jump` | n air jumps of 0.8 h | |
| `dash` | 2.6 x speed for 0.18 s, cooldown 0.45 s, one in the air | |
| surfaces | ice: acceleration x0.12; bouncy: auto jump of 1.6 h | |

Measured: apex error -0.06% (all four tested heights within 2%), 95% speed in 0.13 s, a 90-degree
turn at full speed in 0.12 s, ledge 2.30 m from standing, gap 4.87 m from a run, step 0.37 m,
slope 46 degrees; with a double jump and dash the widest gap is 11.1 m.

Moving platforms: before the rapier step the character records the pose of the body under it;
after the step it applies that body's translation and yaw change, then its own move. A jump keeps
the platform's upward speed. Dynamic bodies block the character and get pushed; they do not push
it back (use `knockback`).

#### Kart

Sphere drives, kart body follows. The physical body is a dynamic sphere (radius 0.5, rotation
locked, no friction, gravity x2, CCD). Each step core's input sets its velocity from a heading we
integrate, and the visible kart is posed from the smoothed ground normal and that heading. A
sphere never catches on trimesh seams or curbs, cannot flip (the visual follows the ground normal,
so self-righting is free), bounces off walls and other karts through the normal solver, and costs
one collider. Grip, turning and drifting are rules on velocity, so turn radius and drift charge
are exact numbers that `capabilities()` measures and agents tune by name. A ray-cast wheel vehicle
(rapier's `DynamicRayCastVehicleController`) was rejected: it flips and spins at arcade speeds,
needs tuning per track, and its turn radius is emergent.

Rules. Throttle acceleration is `accel x (1 - 0.65 (v / top)^2)`. Sideways velocity decays at
grip 11/s (2.6 in a drift, 0.6 in the air) and 85% of the removed sideways speed goes forward, so
cornering does not bleed speed. Yaw rate is `turn`, scaled from 0 at standstill to full at 5 m/s
and down to x0.72 at top speed. A press of `jump` or `alt` hops (2.6 m/s up); holding either with
steer above 0.3 and speed above 40% of top starts a drift that way; steering into it turns x1.3, neutral x0.85,
counter x0.42, and the body yaws 24 degrees into the slide. Drifting 0.55, 1.25 and 2.2 s charges
mini-turbo levels 1, 2 and 3: boosts of 0.45, 0.85 and 1.3 s at 1.32 x top speed and 3 x accel.
Off-road surface: top x0.5 plus drag. Boost pad: a 0.9 s boost. Walls: after the step, the
contact with a mostly horizontal normal decides. Light touches (into-wall speed under 0.8 m/s,
heading less than about 24 degrees into the wall, not pinned) are left to the solver. A hit
below `wall_glance` (0.85, sin of the angle, about 58 degrees) is a glance: the velocity is put
along the wall, plus a small push off it. Below sin 0.5 (30 degrees) its size is the whole speed
times `1 - 0.3 sin^2`, above sin 0.6 only the along-wall part times the same factor, with a smooth
blend between; a steeper hit reflects with 0.35 of the
into-wall speed and loses up to 30%. The heading then turns toward the wall tangent (75% of the
way for glances, which also redirects the velocity along the new heading; 30% for steep hits),
and a kart under 3 m/s with throttle and the nose into the wall counts as pinned and gets the same
treatment, so karts never stick. `ControllerState.wall_normal` carries the contact for the juice:
spark particles at the contact point and a pitched-up skid loop while scraping above 4 m/s, and a
low hit sound with shake on impacts above 3 m/s.

Measured with the defaults (`top_speed` 22, `accel` 18, `turn` 2.6): 95% of top speed in 1.53 s;
full steer at top speed 12.0 m radius with 10.6 degrees of slip; drift radius 8.3 m into the turn,
11.7 neutral, 16.4 counter-steered; levels after 0.38, 0.77 and 1.30 s of full drift; level-3
boost peaks at 29.3 m/s; braking 22 to 0 takes 7.9 m; off-road top 11 m/s. Walls at top speed: a
20-degree graze leaves 21.2 m/s and full speed 0.5 s later, 45 degrees leaves 13 m/s, head-on
bounces back at 5.4 m/s. `tests/vehicles.rs` `kart_glances_off_barriers` drives a kart at top
speed into a wall, W held: at 20 degrees it keeps at least 97% of its speed and drives along the
wall at once, at 30 degrees 93% and at once, at 40 degrees 67% and at once, at 70 degrees it bounces back (31% at the lowest)
and drives along the wall 0.5 s later; no angle stalls. Rivals use the same controller. On a bumpy heightfield for 900 steps the kart never goes below the ground
and its up vector stays above 0.6.

Glances decide close races, because a wobbly novice grazes walls several times a lap. Playtest
racing line, seeds 1-32, novice wins before and after shallow glances kept the whole speed: kart
starter 5 and 6, island-kart 17 and 18, starter without boost pads 19 and 23; good and expert win
all of seeds 1-8 (measured before the rival rubber band under Tracks and races). Riding the barrier does not pay: an expert holding the outside wall for 93-96%
of the lap takes 44.7 s on the starter (racing line 39.3 s), 42.2 s on island-kart (37.1 s) and
29.4 s on `examples/kart` (26.2 s).

Scraping is not riding. Glances keep their speed, but a kart that keeps pressing into a barrier
(heading more than 3 degrees into it, sin above `SCRAPE_INTO` 0.05, or 0.5 m/s of velocity into it)
builds up `scrape` at 3x the step time and loses it at 1x; above 0.6 the top speed is x0.6 and
the excess bleeds off at 16 m/s^2, until the kart leaves the wall. Brief glances never reach the
threshold (`kart_glances_off_barriers` still passes unchanged), while steering into a straight
wall for 4 s holds the kart well under 72% of top (`kart_scraping_along_a_wall_slows_down`).
Holding only W on the island-kart gallery game rode the left barrier around the bean and finished
5th of 6 in 1:45.5; now it touches the barrier 88% of the time and finishes 6th of 6 in 2:35
(`holding_only_the_gas_along_the_barrier_does_not_place`). The racing-line bots do not scrape, so
island-kart's win rates are unchanged (novice 7/8).

#### Marble

A dynamic ball (radius 0.5, friction 1, restitution 0.25) that really rolls. Input applies torque
about `normal x direction`, so it climbs, rolls down slopes and spins like a ball. The torque
fades over the last 15% of `max_speed`, counting spin, so it cannot spin out; the air adds 5 m/s^2
of control; jump sets vertical speed to sqrt(2 g h) with coyote 0.08 s and buffer 0.1 s.
Measured: 13.7 m/s of 14, 95% in 1.15 s, jump 1.58 m of 1.6.

#### Twin-stick and top-down

A dynamic capsule with locked rotation whose horizontal velocity we set each step. Twin-stick:
0 to 7.5 m/s in 0.07 s, stop in 0.06 s; `aim` sets facing at once, independent of movement; `alt`
dashes `dash` metres (4.5) in 0.14 s, invulnerable for the dash plus 0.06 s, cooldown 0.5 s
(state: `dashing`, `dash_ready`, `invulnerable`). Top-down: 5.5 m/s, accelerates in 0.11 s,
facing follows movement smoothly (90 degrees in 0.30 s), no aim.

#### Flyer

Arcade plane: forward speed is held, x turns and banks up to 50 degrees, y pitches up to 55
degrees, no stall. Jump boosts x1.8 for up to 1.5 s (refills at 0.35 s per second), `alt` slows to
45%. Hits reflect it with 0.5 bounce. Measured: cruise 18 m/s, boost 32.4 m/s, turn radius
11.25 m.

#### Tuning by name

`PhysicsWorld::tune(id, name, value)` and `Tuning::{set, get, list}` expose every number above by
name (`jump_height`, `speed`, `top_speed`, `turn`, `air_control`, `coyote_time`, `drift_grip`...,
aliases `jump`, `double_jump`, `dash`, `torque`). Script tuning and the playtester's sweeps use this.

#### capabilities(): reach measured by simulation

`capabilities(&ControllerDesc)` and `capabilities_with(&Tuning, gravity)` build small private
worlds and run the real controller with scripted inputs. Nothing comes from a formula, so a tuning
change or a controller bug shows up in the numbers. Results are cached per tuning.

Fields: `run_speed`, `top_speed`, `time_to_top_speed` (95%), `accel`, `stop_time`, `jump_height`
(held, standing), `min_jump_height` (tap), `max_jump_height` (with air jumps), `ledge_height`
(tallest ledge you can land on from standing next to it), `air_time`, `jump_distance` (running
jump, same level), `jump_gap` (widest gap cleared from a run, jumping at the last coyote moment),
`max_jump_gap` (with air jumps and dash), `step_height`, `max_slope_deg`, `dash_distance`,
`min_turn_radius`, `drift_turn_radius`, `brake_distance`, `offroad_speed`, `boost_speed`, the
running jump `arc` as (dx, dy) points, `ledge_reach(h)` (how far away a ledge of height h can
be) and `can_jump(dx, dy)`. Searches bisect 11 to 12 times (2 mm on gaps).

#### Performance

Release build on a shared x86_64 Linux server, thread CPU time, best of three runs of 3600 steps
(`cargo run --release -p playset-physics --example bench`; the server is shared and busy, so
wall-clock numbers swing up to 10x):

| scene | per step | steps/s | x real time |
|---|---|---|---|
| platformer + 50 dynamic boxes and balls + 8 ledges | 11.6 us | 86 000 | 1440 |
| 8 AI karts racing on a 576-triangle trimesh track (4 laps per minute) | 47 us | 21 000 | 355 |
| twin-stick player + 200 chasing enemies + a bullet every 0.1 s | 0.84 ms | 1 190 | 19 |

One platformer, kart or marble step alone costs 5 to 6 us. `capabilities()` costs about 80 ms of
CPU for a platformer (about 16 000 simulated steps of bisection), 17 ms for a kart, 4 ms for a
marble, about 1 ms for the others, once per tuning. The crate builds for `wasm32-unknown-unknown`.
`cargo run -p playset-physics --example feel_report` prints the jump arcs, acceleration curves,
kart turning, drift and wall numbers quoted above.

#### Known limits

- The platformer is not pushed sideways by dynamic bodies or moving walls, only carried by what it
  stands on; games use `knockback`.
- 200 twin-stick enemies crowding one player cost most of a millisecond per step, nearly all of it
  in rapier's contact solver.
- Native and wasm runs should match bit for bit; no test proves it yet.

### Assets: meshes, prefabs, rigs

Crate `playset-mesh`. Everything is generated from code at load time: no files, no textures, no
third-party data. One prefab builds in 0.1 to 18 ms (dev build), so the engine can build on demand
and cache by `(name, params)`.

**Public API**

- `prefab(name, &params) -> Option<Prefab>`; `prefab_names()`, `prefab_info()` (name, category,
  one-line description, params), `prefab_aliases()`, `resolve_name(name)` (case, spaces and dashes
  forgiven, aliases applied), `suggest(name)` (closest names by edit distance, for error messages).
- `Prefab { parts, collider, rig, flags, anim: AnimParams, sockets }` with `bounds()`, `tri_count()`,
  `merged()` (one mesh in prefab space), `socket(name)` and `pose(&AnimState) -> Vec<Mat4>`.
- `animate(rig, part, &state) -> Mat4` (local transform of one part, default `AnimParams`) and
  `animate_with(rig, part, &state, &params)`.
- `composite(&json) -> Prefab` and `composite_report(&json) -> Composite { prefab, warnings }`:
  models from JSON parts, also reachable as `prefab("composite", {parts: [...]})`.
- `water(width, depth, cells, color)`: a subdivided plane with `flags::WATER`; the renderer moves it.
- `geo` (mesh builder and primitives), `model` (`Model`, `Look`, AO bake) and `util` (seeded RNG,
  value noise, colour helpers) are public for other crates that need procedural meshes.

**Conventions**

- Units are metres, +Y up, forward is +Z, a character's left is +X. Props, characters, vehicles and
  buildings have their pivot at bottom centre, so `pos.y = ground` places them. Rolling things
  (`marble`, `ball`) pivot at their centre. Crops (`carrot`, `wheat`) reach below y = 0 on purpose.
- `Part.mesh` vertices are relative to `Part.pivot`. Core draws part i with
  `entity_matrix * prefab.pose(&state)[i]`. `pose` already contains `translate(pivot)` and the parent
  chain (head, arms, cape and tail follow the body; a tank gun follows the turret; a kart driver
  follows the body), so core needs no hierarchy logic.
- Colours are linear RGB. Named colours and `#hex` go through `playset_scene::parse_color`; params
  also accept `[r,g,b]` in 0..1 or 0..255.
- Faces are counter-clockwise from outside with outward normals. Low-poly parts are flat shaded
  (each triangle has its own vertices); round parts (heads, bodies, car shells) are smooth.
- `Vertex.mat = [roughness, metallic, emissive, baked_ao]`. Lamps, torches, windows, engines and eyes
  carry emissive in `mat[2]`.
- Every prefab takes `seed` (variation in shape, colour shifts, leaf count, rock jag), `color` (main
  colour) and `size` (a number for uniform scale or `[x,y,z]`). Same seed, same mesh.
- Triangle budgets, enforced by tests: props 50 to 700, trees under 400, characters under 1,500,
  vehicles under 2,600, buildings under 4,500, floating islands under 2,000, theme kit props under
  1,500 (planet and space station under 2,600).

**Look.** One warm palette (`prefabs/pal.rs`): saturated but not neon greens and woods, off-white
walls, red, blue and purple roofs, gold for pickups. Flat-shaded faces get a per-face brightness and
hue jitter of about 3 to 6 percent from a hash, so large faces never read as one flat colour. Baked
AO is computed per vertex from analytic sphere occluders: each primitive adds up to 3x3x3 spheres
that fit its bounds, and every vertex is darkened by the spheres of other primitives in front of its
normal, plus a ground term (darker near y = 0 and on downward faces), clamped to 0.28..1. That puts
contact darkening where a roof meets a wall, under hats, between legs and at the base of every prop,
without any texture.

**Rigs and animation.** `AnimState { time, speed, vertical_speed, grounded, turn, action, distance }`.
`distance` is the ground distance travelled, integrated by core (`distance += speed * dt`). Walk
cycles and wheel spin use it, so feet and wheels do not slide when speed changes; when it is 0 the
rig falls back to `time * speed`. `AnimParams` per prefab hold `stride`, `wheel_radius`, `run_speed`,
`flap_rate`, `spin_rate`, `bob` and `scale` (multiplied by `size`).

| rig | parts it drives | motion |
|---|---|---|
| Biped | body, head, leg_l, leg_r, arm_l, arm_r, cape, tail, wing_l, wing_r | idle breathing and look-around; walk and run blended by speed with stride phase from distance, body bob, lean and twist; jump tuck and fall flail from vertical_speed; `action` swings arm_r in a slash: wind-up to the right, across the front, follow-through to the left (attack) |
| Quadruped | body, head, neck, tail, leg_fl, leg_fr, leg_bl, leg_br | diagonal gait from distance, head bob, idle grazing, tail wag |
| Vehicle | body, wheel_fl, wheel_fr, wheel_bl, wheel_br, driver, turret, gun, prop | wheels spin by distance over wheel radius, front wheels steer with `turn` (±24°), body bob, squat on landing, pitch on acceleration, roll into turns, driver leans, turret yaws with turn, prop spins |
| Flyer | body, wing_l, wing_r, arm_l, arm_r, prop | wing flap, hover bob, tilt into motion |
| Spinner | spin (about Y), rotor (about Z), prop, orbit | steady spin with a gentle bob |
| Bobber | body | squash and stretch from vertical_speed and `action` |
| Swayer | crown, sway, cloth | wind sway |
| Swimmer | body, tail, fin_l, fin_r, fin_top | tail beat whose rate and swing grow with speed, phase also driven by distance; body yaw wiggle, bob, pitch from vertical_speed, roll into turns; pectoral fins paddle |

**Animal heroes.** `fox`, `cat`, `dog`, `bunny`, `frog`, `bear`, `penguin`, `duck`, `pig` and
`panda` are player-grade Biped characters on one shared chibi base (`prefabs/animals.rs`): head
radius about 0.36 m on a 0.73 m pear body, so the head is about half the 1.3 m height; legs pivot
at the hips (y 0.30), arms at the shoulders (y 0.60), head at the neck (y 0.69), tail at the rump.
Each species changes only what reads from a chase camera: ear shape (tall tipped, small pointed,
floppy, long, round, none), tail (bushy white-tipped, S-curve, cotton, curl, feathers), two-tone
fur split by face normal (belly, muzzle, face mask) and feet. Eyes are glossy dark ovals with an
emissive highlight; frog eyes sit on top of the head. All take `color` (main fur or skin) and
`belly` (second colour); panda takes `accent` for the black. 860 to 1,400 triangles, stride 0.55 m,
capsule collider 1.3 m by 0.3 m. They read at 1/8 of frame height from behind and from 3/4.

**Theme kits.** Each kit is built to read at 1/8 of a 720 px frame from behind and from 3/4.
Space: `asteroid` (cratered, darker crater floors), `planet` (variant 0 ringed gas giant with a
storm spot, 1 ringed ice giant, 2 earthlike with clouds and ice caps, 3 lava world with glowing
rivers), `satellite` and `space_station`; all four have the pivot at the centre and no ground AO;
satellite and station spin slowly (Spinner, part `spin`; the station's ring is the spinning part).
Canyon: `mesa` is one or two buttes, sometimes tiered, built from strata rings with eroded vertical
grooves, a scree skirt, a darker cap rock and shrubs; `arch_rock` is a jagged tube arch with strata
by height and rubble at the feet. Dungeon: `skeleton` (Biped enemy, glowing eyes, rusty sword;
variant 1 shield, 2 horned helmet; `glow` sets the eye colour), `pillar` (round drums, square
blocks, or broken with rubble), `dungeon_floor` (flagstones over dark mortar, `tiles` per side).
Winter: `snowman` (hat by variant, scarf colour from `color`, head sways) and `ice_block` (gloss,
bottom-to-top colour gradient, cracks, snow cap and icicles). Sea: `fish` (Swimmer rig, four
species by variant, pivot at the centre) and `coral` (staghorn, anemone with swaying tentacles,
sea fan that sways, tube cluster).

**Floating island.** `floating_island` (alias `island`) has its pivot at the centre of the grass
top (y = 0) and hangs below it: a grass disc with a noisy rim and a grass lip, then earth and rock
bands that narrow to an off-centre point, with rock lumps, sometimes a second spike, hanging roots
and loose floating pebbles. `radius` (default 3) sets the width and `depth` (default radius × 1.0
to 1.6 by seed) the height of the underside. With `decor` on (default) a radius of 1.8 or more
usually grows a tree or pine on top, plus rocks, bushes and grass tufts. The collider is
`ColliderHint::Hull` over the 20 rim points of the grass top, 0.07 m above the rim and 0.6 of the
depth thick. The cylinder it replaces was 95 % of the narrower axis and left up to 1.8 m of
visible grass without support; `tests/island.rs` in the playtest crate holds it to 0.15 m.

Mechanism parts work on any rig and follow `action` (0..1): `lid` opens (chest), `door` swings
(door; -1..1 picks the direction), `cap` presses (button), `top` extends (spring), `recoil` kicks
back (cannon). `flame` flickers by itself (torch). Sockets name attachment points in prefab space:
`muzzle` (cannon, towers), `light` (lamp, torch), `head`, `hand_r`, `top` (platform), `driver` and
`exhaust` (vehicles), `fuse` (bomb), `waterline` (boat).

Grass, flowers, trees and palms carry `flags::WIND`; the renderer bends their vertices by height.

**Composite models from JSON.** `composite(json)` accepts an array of parts or
`{parts, rig, collider, color, scale, outline, wind, seed}`. A part is a primitive or an embedded
prefab:

```json
{"parts": [
  {"shape": "sphere", "radius": 0.6, "at": [0, 0.6, 0], "color": "white"},
  {"shape": "cone", "radius": 0.06, "height": 0.3, "at": [0, 2.05, 0.38], "rot": [90, 0, 0], "color": "orange"},
  {"shape": "sphere", "radius": 0.045, "at": [0.11, 2.15, 0.26], "color": "black", "mirror": "x"},
  {"shape": "cylinder", "radius": 0.3, "height": 0.2, "at": [0.7, 0.3, 0.9], "axis": "x", "part": "wheel_fl"},
  {"prefab": "pine", "at": [1.7, 0, -0.8], "scale": 0.7, "params": {"snow": true}},
  {"socket": "muzzle", "at": [0, 1, 1]}
], "rig": "vehicle"}
```

- Shapes: box, rounded_box, sphere, ico, hemisphere, cylinder, cone, frustum, capsule, torus,
  wedge, prism, pyramid, plane, star, heart, plus aliases (cube, ball, dome, tube, pipe, disc, pill,
  ring, donut, ramp, slope, hexagon and more). A primitive is centred on `at`. An embedded prefab
  keeps its own pivot (bottom centre) at `at`; `{"prefab": "box"}` therefore sits on `at`.
- Size: `size` as a number or `[x,y,z]` full extents, or `radius`/`r`, `height`/`h`, `width`,
  `depth`. Torus takes `radius` and `thickness`, `rounded_box` takes `bevel`, `frustum` takes
  `radius_top`.
- Placement: `at` (or `pos`, `position`), `rot` in degrees `[x,y,z]` or a number for yaw (also
  `yaw`, `pitch`, `roll`), `axis` ("x", "z" or a vector) to point the shape's Y axis, `scale`.
- Material: `color` (name, `#hex`, `[r,g,b]`), `emissive` (number or true), `roughness`,
  `metallic`, `smooth` or `flat`. Spheres, capsules, tori and rounded boxes are smooth by default.
- Repetition: `mirror` ("x", "z", "xz" or true) adds mirrored copies; `repeat` n with `step`
  `[x,y,z]` and/or `step_rot` makes arrays (with neither, the copies go evenly around Y).
- Animation: `part` puts the shape into a named part (its pivot is `pivot` or the first `at` of
  that part). Rig part names make a composite animate like a built-in: wheel_* parts spin and
  steer, leg_* parts walk, fin_l/fin_r parts swim, `spin` rotates, `lid` opens with action. With no
  `rig` given, the rig is guessed from the part names.
- Forgiving: an unknown shape becomes a box and adds a warning naming the nearest shapes and
  prefabs; a bad colour becomes grey with a warning; a JSON string is parsed; an empty spec yields
  a small magenta box. The model is one merged mesh per part with baked AO across all parts, so a
  40-part composite costs one draw per animated part, not 40 instances.

**Prefab list** (128 names, 114 aliases). `seed`, `color` and `size` apply to every prefab.

**primitive** (12)

| name | what | params |
|---|---|---|
| `block` | box, bottom at y=0 | size [x,y,z], color, bevel, roughness, metallic, emissive |
| `rounded_block` | bevelled box | size, color, bevel |
| `sphere` | low-poly sphere centred on the pivot | size, color, detail 0-3, smooth |
| `cylinder` | cylinder, bottom at y=0 | size, color, segments |
| `cone` | cone, bottom at y=0 | size, color, segments |
| `capsule` | smooth capsule, bottom at y=0 | size [diameter,height,diameter], color |
| `torus` | ring lying flat | size [diameter,thickness,diameter], color, thickness |
| `ramp` | wedge rising toward -z | size [width,height,length], color |
| `prism` | n-sided prism, bottom at y=0 | size, sides, color |
| `plane` | flat subdivided ground plane | size [x,_,z], cells, color |
| `water` | water surface (renderer animates it) | size [x,_,z], cells, color |
| `composite` | model built from JSON parts [{shape, size, at, rot, color, part}] or embedded prefabs | parts, rig, collider, color, scale |

**nature** (22)

| name | what | params |
|---|---|---|
| `tree` | round leafy tree | seed, color (leaves), trunk, height |
| `pine` | conifer of stacked cones | seed, color, tiers, snow |
| `palm` | palm tree with curved trunk | seed, color, height |
| `birch` | slim white birch | seed, color |
| `dead_tree` | bare branching tree | seed, color |
| `bush` | round bush | seed, color, berries |
| `rock` | rounded rock | seed, color, moss |
| `rock_flat` | flat slab rock | seed, color, moss |
| `rock_tall` | tall pointed rock spire | seed, color |
| `boulder` | large mossy boulder | seed, color, moss |
| `cliff` | chunky layered cliff block | seed, color, width, height |
| `grass` | grass tuft (sways in wind) | seed, color |
| `flowers` | small flower patch | seed, color |
| `mushroom` | spotted toadstool | seed, color |
| `log` | fallen log | seed, color, length |
| `stump` | tree stump | seed, color |
| `cloud` | puffy cloud | seed, color |
| `mountain` | distant mountain with snow cap | seed, color, snow |
| `floating_island` | floating island: grass top with an irregular rim, rocky underside tapering to a point, hanging roots; pivot at the centre of the grass rim (top is y=0) | seed, color (grass), earth, rock, radius, depth, decor |
| `cactus` | saguaro cactus | seed, color |
| `mesa` | layered red rock butte with strata bands, scree skirt, sometimes two tiers, shrubs and boulders | seed, color (rock), height, radius |
| `arch_rock` | natural sandstone arch with strata bands, rubble and shrubs at the feet | seed, color (rock), span, height |

**prop** (22)

| name | what | params |
|---|---|---|
| `crate` | wooden crate | seed, color |
| `barrel` | wooden barrel | seed, color |
| `chest` | treasure chest, part lid opens with action | color |
| `flag` | goal flag on a pole, cloth sways | color, height |
| `checkpoint` | checkpoint / start-finish arch | color, width |
| `sign` | wooden signpost | color |
| `fence` | fence segment along x | color, length |
| `lamp` | street lamp post (emissive) | color |
| `torch` | wall/ground torch with flame (emissive) | color |
| `bench` | park bench | color |
| `well` | stone well with roof | color |
| `cannon` | cannon, part recoil, socket muzzle | color |
| `bomb` | round bomb with fuse | color |
| `spring` | spring pad, part top extends with action | color |
| `button` | floor button, part cap presses with action | color |
| `door` | wooden door in a frame, part door swings with action | color |
| `portal` | glowing portal ring | color |
| `target` | archery target | color |
| `traffic_cone` | traffic cone | color |
| `tyres` | stack of tyres | color, count |
| `platform` | grass-topped floating platform, top at y=height | size [w,h,d], color, style grass/stone/wood/ice |
| `marble` | rolling marble ball, pivot at centre | color |

**pickup** (5)

| name | what | params |
|---|---|---|
| `coin` | spinning gold coin | color |
| `gem` | faceted gem | color |
| `heart` | heart pickup | color |
| `key` | golden key | color |
| `star` | five-point star pickup | color |

**hazard** (1)

| name | what | params |
|---|---|---|
| `spikes` | spike trap tile | color, width |

**building** (10)

| name | what | params |
|---|---|---|
| `house` | cottage with gable roof | seed, color (roof), wall, variant 0-2 |
| `house_tall` | two-storey townhouse | seed, color (roof), wall, variant 0-2 |
| `hut` | round thatched hut | seed, color |
| `tower` | round stone tower with cone roof | seed, color (roof) |
| `windmill` | windmill, part rotor spins (Spinner) | seed, color, sail |
| `castle_wall` | crenellated castle wall segment along x | color, length |
| `castle_tower` | castle corner tower with battlements | color, roof, roof_color |
| `bridge` | arched wooden bridge along z | color, length |
| `barn` | red barn | color |
| `market_stall` | market stall with striped awning | color |

**character** (22)

| name | what | params |
|---|---|---|
| `fox` | chibi fox hero with bushy white-tipped tail (Biped) | color (fur), belly |
| `cat` | chibi cat hero with curled tail and whiskers (Biped) | color (fur), belly |
| `dog` | chibi puppy hero with floppy ears and red collar (Biped) | color (fur), belly |
| `bunny` | chibi bunny hero with long ears (Biped) | color (fur), belly |
| `frog` | chibi frog hero with big eyes on top (Biped) | color (skin), belly |
| `bear` | chibi bear hero with round ears (Biped) | color (fur), belly |
| `penguin` | chibi penguin hero with flipper arms (Biped) | color (back), belly |
| `duck` | chibi duckling hero with wing arms (Biped) | color (feathers), belly |
| `pig` | chibi pig hero with snout and curly tail (Biped) | color (skin), belly |
| `panda` | chibi panda hero (Biped) | color (white fur), accent (black fur) |
| `skeleton` | chibi skeleton enemy with glowing eyes and a rusty sword (Biped); variant 1 adds a shield, 2 a horned helmet | color (bone), glow, variant 0-2 |
| `hero` | chibi hero (Biped) | color (tunic), hair, skin |
| `knight` | armoured knight with sword and shield (Biped) | color (plume/cloth) |
| `robot` | friendly robot (Biped) | color |
| `wizard` | wizard with hat and staff (Biped) | color |
| `slime` | bouncy slime (Bobber) | color |
| `bat` | bat (Flyer) | color |
| `chicken` | chicken (Biped) | color |
| `cow` | cow (Quadruped) | color |
| `sheep` | fluffy sheep (Quadruped) | color |
| `ghost` | floating ghost (Flyer) | color |
| `golem` | boss rock golem with glowing core (Biped) | color, glow |

**space** (4)

| name | what | params |
|---|---|---|
| `asteroid` | lumpy cratered space rock, pivot at the centre | seed, color, radius |
| `planet` | planet, pivot at the centre: 0 ringed gas giant with a storm spot, 1 ringed ice giant, 2 earthlike with clouds and ice caps, 3 lava world | seed, variant 0-3, color, radius, ring |
| `satellite` | gold-foil satellite with solar wings and a dish, slow spin (Spinner, part spin) | color (foil) |
| `space_station` | space station with a spinning habitat ring, solar arrays and a docking port (Spinner, ring is part spin) | color (accent) |

**dungeon** (2)

| name | what | params |
|---|---|---|
| `pillar` | stone pillar: 0 round drums, 1 square blocks, 2 broken with rubble; moss at the base | seed, variant 0-2, color, height, width |
| `dungeon_floor` | square of flagstone tiles over dark mortar, some cracked or missing, moss in the gaps; top at y 0.15 | seed, color, tiles (per side, 1-8), tile (metres) |

**winter** (2)

| name | what | params |
|---|---|---|
| `snowman` | snowman with coal face, carrot nose, stick arms and a striped scarf; hat 0 top hat, 1 beanie, 2 bucket; head sways (Swayer, part crown) | seed, variant 0-2, color (scarf) |
| `ice_block` | glossy ice block with bevel highlights, cracks, bubbles, snow cap and icicles: 0 cube, 1 tall, 2 slab | seed, variant 0-2, color |

**sea** (2)

| name | what | params |
|---|---|---|
| `fish` | cartoon fish, pivot at the centre (Swimmer): 0 clownfish, 1 blue tang, 2 goldfish, 3 striped | seed, variant 0-3, color |
| `coral` | coral on a rock: 0 staghorn, 1 brain, 2 sea fan (sways, part sway), 3 tube cluster | seed, variant 0-3, color |

**vehicle** (7)

| name | what | params |
|---|---|---|
| `kart` | go-kart with driver (Vehicle) | color, driver |
| `car` | rounded hatchback car (Vehicle) | color |
| `truck` | pickup truck (Vehicle) | color |
| `boat` | small motor boat | color |
| `plane_vehicle` | propeller plane (Vehicle, part prop) | color |
| `spaceship` | spaceship with glowing engines | color |
| `tank` | cartoon tank (Vehicle, part turret) | color |

**farm** (6)

| name | what | params |
|---|---|---|
| `wheat` | wheat crop, stage 0-3 | stage, seed |
| `carrot` | carrot crop, stage 0-3; item: true gives a pulled carrot | stage, seed, item |
| `pumpkin` | pumpkin crop, stage 0-3 | stage, seed, color |
| `soil` | tilled soil plot | size [x,_,z], wet |
| `watering_can` | watering can | color |
| `scarecrow` | scarecrow | color |

**defense** (4)

| name | what | params |
|---|---|---|
| `tower_arrow` | archer tower, socket muzzle | color, level 1-3 |
| `tower_cannon` | cannon tower, part turret, socket muzzle | color, level 1-3 |
| `tower_magic` | magic crystal tower, part spin, socket muzzle | color, level 1-3 |
| `creep` | small enemy: 0 beetle (Quadruped), 1 blob (Bobber), 2 goblin (Biped) | color, variant 0-2 |

**sports** (7)

| name | what | params |
|---|---|---|
| `ball` | football, pivot at centre | color |
| `goal` | football goal with net | color, width |
| `bowling_pin` | bowling pin | color |
| `golf_flag` | golf cup with flag (Swayer) | color |
| `golf_hole` | golf cup in a green disc | color |
| `domino` | domino tile standing up | color, seed |
| `plank` | wooden plank | color, length |

Aliases: meteor→asteroid, space_rock→asteroid, gas_giant→planet, moon→planet, station→space_station, butte→mesa, plateau→mesa, natural_arch→arch_rock, rock_arch→arch_rock, skelly→skeleton, undead→skeleton, column→pillar, tiles→dungeon_floor, floor_tiles→dungeon_floor, flagstones→dungeon_floor, snow_man→snowman, ice→ice_block, ice_cube→ice_block, clownfish→fish, goldfish→fish, reef→coral, island→floating_island, sky_island→floating_island, floating_platform→floating_island, kitten→cat, kitty→cat, puppy→dog, doggo→dog, rabbit→bunny, hare→bunny, bunny_rabbit→bunny, toad→frog, teddy→bear, teddy_bear→bear, duckling→duck, piggy→pig, piglet→pig, panda_bear→panda, little_fox→fox, model→composite, custom→composite, compound→composite, box→block, cube→block, bevel_box→rounded_block, wedge→ramp, ball_primitive→sphere, oak→tree, round_tree→tree, tree_round→tree, fir→pine, pine_tree→pine, spruce→pine, palm_tree→palm, birch_tree→birch, bare_tree→dead_tree, stone→rock, rock_round→rock, slab→rock_flat, spire→rock_tall, cliff_chunk→cliff, grass_tuft→grass, flower→flowers, toadstool→mushroom, box_crate→crate, treasure→chest, goal_flag→flag, arch→checkpoint, start→checkpoint, finish→checkpoint, signpost→sign, lamp_post→lamp, streetlight→lamp, spring_pad→spring, jump_pad→spring, bounce_pad→spring, spike→spikes, trap→spikes, switch→button, teleporter→portal, bullseye→target, cone_traffic→traffic_cone, tyre_stack→tyres, tires→tyres, tire_stack→tyres, cottage→house, townhouse→house_tall, player→hero, character→hero, enemy→slime, blob→slime, boss→golem, go_kart→kart, racer→kart, pickup_truck→truck, airplane→plane_vehicle, aeroplane→plane_vehicle, ship→spaceship, rocket→spaceship, ufo→spaceship, football→ball, soccer_ball→ball, pin→bowling_pin, hole→golf_hole, board→plank, crop→wheat, archer_tower→tower_arrow, cannon_tower→tower_cannon, mage_tower→tower_magic, minion→creep, dirt→soil, stall→market_stall, wall→castle_wall, keep→castle_tower.

**Previews and tests.** `cargo run -p playset-mesh --example sheet -- --out DIR [--mode
prefabs|seeds|poses] [--only names,categories] [--size 320] [--params JSON] [--az deg] [--el deg]
[--env preset] [--ground none|#hex] [--frac 0.125]` renders each prefab with the real renderer
offscreen and writes PNGs plus `stats.tsv` (triangles, parts, dimensions, build time, rig, and the
measured fraction of frame height the prefab covers). `--frac` places the camera so the prefab's
height (or half its footprint, if larger) covers that fraction of the frame; this is the chase
readability check. `tests/mesh.rs` checks every prefab for three seeds: finite data, unit normals,
faces agreeing with their normals, AO range, triangle budget, ground contact, determinism, the
size and colour params, name resolution, rig poses and composite parsing.

### Renderer and look

`playset-render` is a forward HDR renderer on wgpu 31. One set of WGSL shaders serves three
targets: offscreen (`Renderer::new_offscreen*`, `capture()` returns tightly packed sRGB RGBA8),
a native window (`new_window`, any winit window) and a web canvas (`new_canvas`, WebGPU when the
browser really has it, otherwise WebGL2 through wgpu's GL backend). The device is always created
with `Limits::downlevel_webgl2_defaults()` (texture sizes from the adapter), no compute and no
storage buffers, so a native run hits every limit the browser will. Two tests keep it that way:
`tests/shaders.rs` validates every module with naga and translates every entry point to GLSL ES
3.00, and `tests/gl_backend.rs` renders a frame with every feature on `Backends::GL` (run on the
box with Mesa llvmpipe through EGL: `PLAYSET_REQUIRE_GL=1`). One GLSL rule shaped the shaders: a
depth texture cannot be read with `textureLoad` there, so the prepass depth is bound as an
unfilterable float texture.

Frame, in order (`render(&Frame)`):

1. CPU prep (`prep.rs`): camera matrices (reverse Z), frustum culling against mesh bounds,
   instances batched by mesh (one draw per mesh and pass), transparent instances (`tint.a < 1`)
   sorted back to front, point lights culled and the 16 most relevant kept, billboard particles
   sorted far to near, cube and shard particles turned into instances.
2. Sun shadows: 3 cascades in one 2048 depth array, split by a 0.82 log/linear blend over
   `env.shadow_distance`; each cascade is a bounding sphere snapped to shadow texels so shadows do
   not swim, with per-cascade culling, slope and normal-offset bias. Sampled with a 10-tap
   rotated PCF, cascades cross-faded with dither, faded out at the far end.
3. Prepass: view normals and depth (single sample), used by SSAO, water depth and soft particles.
4. SSAO at half resolution (12 samples, hemisphere), then a 5x5 depth-aware blur. It multiplies
   only ambient light, together with the baked vertex AO in `Vertex.mat[3]`.
5. Main pass, 4x MSAA into Rgba16Float: opaque meshes, inverted-hull outlines (`flags::OUTLINE`
   or `env.outline`; hull normals are smoothed per position so hard-edged meshes outline
   cleanly), sky behind everything, water, transparent meshes, particles. Resolved to HDR.
   When the frame has glass (`flags::GLASS`), the pass stops after water, the resolved HDR is
   copied to a scene texture, and a second pass (same MSAA colour and depth, loaded) draws the
   glass, then transparent meshes and particles. Frames without glass keep the single pass.
6. Bloom: 6-level mip chain, 13-tap downsample with Karis average and a soft threshold on the
   first level, tent upsample added back up the chain.
7. Post: exposure, tone mapping, grading (saturation, contrast as an S-curve, warmth), vignette,
   fade colour, sRGB encode when the target is not an sRGB format, blue-noise dither.
8. HUD on top of the final image (see below).

Point lights fade as `window(d / range)^2 / (1 + (d / reach)^2)` with `reach = max(range / 5, 1)`,
so the stated range is the distance a torch or lamp really lights (lights with range 5 or less are
unchanged). A `dungeon_floor` shrunk with `size` also shrinks in height; on the flat ground plane
the core lifts it so its top stays 4 cm above the ground instead of disappearing under it. `check`
warns `playfield_dark` when the median brightness of the ground 1.2 to 3.6 m around the player is
below 0.07 in a game camera that looks down.

Shading (`mesh.wgsl`). Stylized PBR: wrapped Lambert so shadow terminators stay soft, GGX
specular from `Vertex.mat` (roughness, metallic), optional toon ramp (`env.toon`). Ambient is a
hemisphere from the sky colours with a cool tint: the up-facing part leans to the zenith colour,
so shadows read cool against a warm sun, as in A Short Hike or Tiny Glade at sunset. A small sky
reflection and a rim term keep dark sides readable. Emissive is `Vertex.mat[2]` (windows, lamps)
plus `Instance.emissive` (`glow` in scripts, hit flashes); both feed bloom. Instance glow takes
the hue of the albedo scaled to full brightness, so a gold pad glows gold and a cyan gem glows
cyan; only an albedo pushed above 1 (the hit flash raises the tint to 2.5) glows toward white. Point lights fall off as
`intensity / (d^2 + 1)` times a smooth window to `range`, so intensity is roughly brightness at
1 m. Every lit surface gets world-space macro variation (low-frequency value and hue noise over
tens of metres) plus fine grain, so a large flat plane never reads as one flat colour or shows a
repeating tile; `Instance.flags` bit 64 turns it off (UI-like props, exact colours). Albedos
whose green clearly dominates (grass, leaves, terrain) are pulled toward grey and warmed toward
olive in the shader, in proportion to how green they are, so pure palette greens such as
`#5fae4b` render as the soft yellow-green of the island shot rather than neon; reds, blues,
greys and skin tones are untouched. The day preset also uses a slightly warmer sun and neutral
saturation (1.0). The ambient sky term is clamped to blue so a pink sunset zenith does not tint
grey asphalt violet. When the camera looks steeply down (topdown, twinstick, high follow
cameras; from about 33 degrees below the horizon, fully at 53), the sun used for shading and
shadows is lifted to at least 50 degrees elevation, with 15 % less intensity and 10 % more sky
fill, so a low golden-hour sun does not cover the play area in long shadows. The sky still uses
the scene's own sun. `flags::WIND`
sways vertices by height; `flags::UNLIT` skips lighting.

Sky and fog (`sky.wgsl`, `common.wgsl`). The sky is analytic: a three-band gradient (horizon,
middle, zenith) whose horizon colour depends on the direction to the sun (warm on the sun side,
cooler opposite, strongly so when the sun is low), a warm band near the sun at sunset, sun disc
and halo, two layers of fbm clouds (`env.clouds`), stars and a moon at night (`env.stars`).
Below the horizon the sky draws a lit ground plane fading into fog, and the same fog function
shades geometry: exponential height fog with analytic integration plus a fade to the horizon
colour near the camera's far plane, so distant ground melts into the sky instead of ending in a
line. Fog colour also follows the sun direction.

Open space. The `space` preset (`env.deep_space`) with `ground: false` (`env.open_below`) and no
water has no horizon: no ground plane is drawn, one gradient along a tilted band covers the whole
sphere, stars continue all the way down, the nebula noise has no seam, distant rocks fade into it,
and no sea of clouds is placed under the level. The renderer learns this from a negative `fog.w`.
Every other sky, and space with a ground, keeps the plane below eye level.

Water (`flags::WATER` meshes, or `env.water_level` which adds a large camera-snapped grid). Gerstner-like
waves in the vertex shader, normal from summed waves plus detail noise. Colour comes from the
water depth read from the prepass: turquoise shallows to a deep colour (`env.water_color`), so
the shoreline has no edges of its own; opacity grows with depth. Fresnel sky reflection, sun
glints, and a thin animated foam line where depth goes to zero (plus two faint moving lines).

Particles (`particles.wgsl`) come from `Frame.particles`: camera-facing billboards (soft glow,
ring, smoke lit by the sun with a fake sphere normal, velocity-stretched streaks), all with soft
depth fade against the prepass, plus lit cubes and shards drawn as instances. `playset-fx`
simulates them (drag, gravity, wind, floor bounce, size and colour curves) and ships 26 presets:
explosion, dust, sparkle, smoke, confetti, splash, fire, embers, magic, hit, coin_burst, trail,
skid, boost, snow, rain, leaves, heal, shockwave, debris, puff, death, jump, land, pickup,
portal, plus racing presets meant to be emitted every step: `drift_sparks` (tinted per drift
tier), `boost_flame` (exhaust flame, `dir` = backwards), `speed_lines` (emit at the camera with
`dir` = camera forward; radial streaks for speed feel), `dirt`, `exhaust` and `spark`.
Continuous presets run as emitters (`start`, `move_emitter`, `stop`) or spawn a step's worth per
`emit`. Streak particles are stretched along their world velocity and widened across the view
direction, so streaks flying at the camera read as radial lines.
`speed_lines` places each streak 2.2 to 3.8 m ahead in the lower side edges of the view, under
the horizon worked out from the camera pitch, so none crosses the sky or the middle of the screen.
`Fx::carry` (set by the race code to the kart velocity) moves them along with the kart without
changing their stretch.

Tone mapping. Default is Khronos PBR Neutral: in a side-by-side on the showcase scenes it kept
the authored palette (saturated toy colours) where AgX washed them out and ACES shifted hues.
AgX and ACES stay available in `RenderOptions::tonemap`. The Neutral highlight desaturation is
lowered to 0.04 (Khronos uses 0.15), so glowing colours keep their hue and only far
over-exposed highlights drift to white. After grading, a saturation knee in sRGB space keeps
the hue and the brightest channel and eases HSV saturation above 0.7 toward a ceiling of 0.85:
an agent's `#b04a2c` canyon rock under a sunset stays terracotta instead of reaching pure red,
and saturated blues and greens stop at the same ceiling.

Glass (`fs_glass`, `glass: true` in scripts, `flags::GLASS`). The surface is treated as a ball
lens around the point one bounding radius behind it: the view ray refracts in (IOR 1.5), crosses
the chord, refracts out, and lands on the scene behind at the depth found in the prepass; that
point is projected and the copied scene is sampled there, so a marble shows the world inverted
and magnified. The transmitted light is tinted by the albedo hue, more strongly through the
thicker middle (Beer-Lambert style), and dimmed by Fresnel. Added on top: sky reflection by
Fresnel, a sharp sun highlight that respects shadows, a faint albedo rim and a soft glint on the
side away from the sun. Samples that would land on something in front of the glass fall back to
the straight-through pixel. Glass casts a normal shadow, is not in the prepass (so SSAO and
soft particles see through it), and works on WebGL2 (`tests/gl_backend.rs` checks a green wall
shows through a glass cube on Vulkan and on GL).

HUD (`hud.rs`, `hud.wgsl`). Text is one signed-distance-field atlas of Fredoka (variable font
baked at weight 600) with Latin-1, common punctuation, GPOS kerning pairs and drawn symbols
(stars, hearts, arrows, checks, crosses, shapes) that the font lacks. The atlas (1024x356,
RLE-packed, about 270 KB) is generated by `cargo run -p playset-render --example font_atlas` and
embedded. Text with `shadow: true` gets a dark outline and a soft drop shadow; rects are rounded
with analytic anti-aliasing; bars have a back plate, an inset glossy fill and a soft shadow.
`HudItem` sizes and offsets are pixels at a 1080-pixel-high reference and scale with the window
(`h / 1080`, but never below 0.72 when the width allows, so a 720p laptop window keeps readable
labels; `Renderer::hud_scale()`). `WorldText` and `WorldBar` are projected from world positions,
shrink a little with distance, fade out beyond 60 m and are drawn far to near. All HUD items are
one vertex buffer and one draw call. `Renderer::measure_text` gives the size of a string for
layout.

Costs (RTX 3070, Vulkan, 1920x1080, MSAA 4x, all effects on, GPU timestamps averaged over 60
frames, showcase scenes of 60-300 instances, before the HUD pass existed):

| scene | total | main | shadows | prepass | SSAO | bloom | post |
|---|---|---|---|---|---|---|---|
| island (sunset, water) | 1.15 ms | 0.78 | 0.04 | 0.03 | 0.15 | 0.10 | 0.06 |
| track (day, 300 instances) | 0.80 ms | 0.37 | 0.13 | 0.03 | 0.14 | 0.09 | 0.05 |
| night (16 point lights) | 1.58 ms | 1.08 | 0.14 | 0.05 | 0.16 | 0.09 | 0.06 |
| fx (296 particles) | 0.79 ms | 0.45 | 0.04 | 0.02 | 0.15 | 0.09 | 0.05 |

The GPU is shared with other jobs, so single runs vary by up to 4x; these are quiet-machine
averages. Stress scene (`showcase --profile --frames 120 bench`: 2,026 instances of 8 prefabs,
2,102 particles, 19 HUD items, 1080p): 1.55 ms GPU (main 0.95, shadows 0.17, prepass 0.15,
SSAO 0.14, bloom 0.09, post 0.05, HUD 0.006), 2.7 ms wall per frame including CPU prep and a
full device sync. The same scene on Metal (Apple M4 Max laptop, debug-opt build): 2.8 ms wall at
1080p, 2.5 ms at 720p; Metal does not report per-pass timestamps here, so only wall time is
given. The HUD is one draw call and costs microseconds. Smoke particles use a noise-warped
gaussian falloff, so puffs have soft, uneven edges rather than a disc outline.

Conventions: meshes are counter-clockwise front faces (the outline pass culls front faces of the
hull); vertex and environment colours are linear; mesh ids `u32::MAX-3..=u32::MAX` are reserved
for built-in meshes (particle cube and shard, water grid).

### Audio

`playset-audio` makes every sound in plain Rust at run time: there are no audio files. It is
deterministic (seeded, no clocks, no threads inside the mixer), has no dependencies besides
`playset-scene` (and `cpal` behind the `device` feature), and compiles for
`wasm32-unknown-unknown` with no imports.

**Seam.** Core emits `AudioCmd`s. `Mixer::new(sample_rate)`, `Mixer::handle(&AudioCmd)`,
`Mixer::render(&mut [f32])` (interleaved stereo) are the whole contract; `render_planar(l, r)` is
the same output split for WebAudio. `Mixer::sfx_names()`, `loop_names()` and `music_styles()`
list what exists; names are matched case-insensitively with a small alias table (`explode`,
`victory`, `pew`, `ocean`, `chill`, ...). Unknown names are counted in `stats.unknown` and
ignored, never a panic. `Sfx.pitch` scales every oscillator and filter of the preset (1 = as
designed, clamped to 0.25..4), `volume` is linear, `pan` is -1..1. `Music { bpm: 0, key: "" }`
means the style's own tempo and a seeded key; asking again for the music that is already playing
does nothing, so `g.music("upbeat")` on every restart is safe. `LoopStart` with a loop name
(`engine`, `skid`, `wind`, `birds`, `crickets`, `waves`, `fire`, `rain`) starts a continuous
generator; for `engine` the pitch is engine speed (1 = idle, about 3 = redline) and volume doubles
as throttle (it opens the filter). An `Sfx` with a loop name plays that loop until stopped by id
`0xFFFF0000 + n`; games should use `LoopStart`.

**Synth voice** (`synth.rs`). A `Patch` is up to six `Layer`s plus a gain and reverb/delay
sends. A layer is one oscillator (sine, triangle, polyBLEP saw, polyBLEP pulse with duty sweep,
white, pink (Kellet), brown, sample-and-hold noise (the sfxr "pitched noise", rate = freq), NES
15-bit LFSR long and short mode, and "metal": six detuned squares at the TR-808 cymbal ratios)
with: an ADSR with hold and curve exponent (linear attack, power-curve decay and release that
reach exactly zero), a start delay, a pitch envelope (from/to semitones over a time with a curve),
up to six sfxr-style pitch steps (arpeggio jumps), an optional retrigger period (sfxr "repeat"),
delayed vibrato, tremolo, FM (sine carrier, ratio, index envelope; FM layers carry a 20 Hz DC
blocker because a 1:1 ratio puts a sideband at 0 Hz), up to three unison oscillators with detune
and stereo width, a Simper/Zavalishin TPT state-variable filter (LP/HP/BP) whose cutoff glides
exponentially from/to over a time and can track the note, soft-clip drive, sample-rate reduction
and bit crush. Control values (pitch, duty, FM index, cutoff) update every 16 samples; amplitude
is per sample. Voices are rendered layer by layer into a 128-sample block.

**Sfx presets** (`sfx.rs`, 52). Each is a function of a seeded RNG, so every trigger is a
slightly different take (pitch jitter of 0.1 to 1.5 semitones depending on the sound, cutoff and
length jitter of 10 to 30 %); repeats inside 60 ms are also 2.5 dB softer, so rapid fire never
machine-guns. Recipes follow sfxr/jsfxr/ZzFX practice and classic console sounds:

| preset | how it is built |
|---|---|
| jump / double_jump | pulse (duty 22→45 %) plus triangle an octave down, pitch rises an octave with a fast-start curve; double adds two FM sparkle pings and a pink-noise air sweep |
| land / step / place / plant | sine thump with a short downward pitch drop, band-passed brown/pink noise burst; step randomises surface colour (band 1.1–2.1 kHz) and adds a tiny heel tick |
| coin | the Mario coin: square B5 for ~72 ms then E6 (+5 semitones) decaying 0.34 s, an FM octave layer for shine |
| gem / magic / heal / chest / unlock | FM bells (ratio 4 harmonic or 3.5 inharmonic, index decaying) in a rising major or pentatonic arpeggio, band-passed tremolo noise shimmer, more reverb |
| pickup / pop | triangle "bwip" up 19 semitones in 70 ms plus a pulse ping; pop is a sine up 17 semitones in 30 ms with a noise tick |
| powerup / level_up / checkpoint | pulse arpeggio C-E-G up two octaves at 50–70 ms steps with duty sweep 50→12.5 %, triangle doubling, saw sweep or final FM chord with shimmer |
| hit / punch / hurt | band-passed noise crack with drive, pulse or sine body dropping 10–18 semitones; hurt is the sfxr hurt (pulse 480 Hz sliding down 16 semitones, sample-rate reduced) |
| death / enemy_die | saw and pulse falling three octaves with vibrato through a closing low-pass; enemy_die is shorter, bit-crushed, with a noise puff |
| explosion / small_explosion / cannon | sfxr pitched noise (sample-and-hold rate 3.6 kHz falling 30 semitones) through a closing low-pass with drive, brown-noise body, a sine boom from 68 Hz falling an octave, a white-noise crack |
| laser / shoot / shotgun | pulse 1.6 kHz falling two octaves with duty sweep, saw and FM zap layers; shoot is a short blaster with noise crack and thump; shotgun is a long low-passed noise blast with boom and two pump clicks at 0.42 and 0.52 s |
| click / tick / ui_hover / select / back / error | 1–2 ms sine and noise ticks; select is a pulse fifth up, back a fourth down; error two 155 Hz square-saw buzzes |
| win / lose (sfx) | win: saw brass "ta-da-da-daa" C5-E5-G5-C6 with a pulse and triangle harmony, timpani, cymbal and an FM sparkle run; lose: four "wah" notes G4-F#4-F4-E4 through a resonant low-pass sweep, the last with vibrato |
| whoosh / dash / swing / throw / harvest | pink noise through a band-pass sweeping up (380 Hz→2.6 kHz for whoosh, faster and higher for swing and dash) under a swell envelope |
| splash / water_pour | low-passed white noise burst, tremolo-gated noise droplets and three sine bubbles with rising pitch; pour is high-Q band-passed noise rising 320→1150 Hz (the vessel filling) with bubbling |
| bounce / boing | sine and triangle chirp up an octave; boing is a triangle gliding up with 12 Hz vibrato plus a resonant band-passed saw "twang" |
| boost | three-voice unison saw rising 19 semitones through an opening low-pass, pink-noise rush, sub sine |
| countdown / go / alarm | 880 Hz square beep, 1760 Hz "go" with vibrato; alarm alternates 830 and 659 Hz every 130 ms |
| door / build | creak (92 Hz saw with 23 Hz vibrato and tremolo through a resonant band-pass) then a thud and latch click; build is two wooden "tok"s (sine with pitch drop plus a narrow noise band at 4.2x) and a chime |

**Ambient loops** (`ambient.rs`) are generators, not patches, so they never repeat. Wind:
two pink-noise band-passes whose centres and gain wander on slow random targets (1–5 s), plus
an occasional high-Q whistle. Birds: three species of sine chirps (falling 1.25→0.8, rising
0.8→1.3, trilled at 38 Hz) in calls of 2–6 notes, 0.6–3.2 s apart, panned per call. Crickets:
two insects at 4.3 and 4.7 kHz, chirps of 3–4 pulses of 17 ms every 0.55–1.0 s, with 250 Hz
rasp, over low night air. Waves: decorrelated pink noise per channel through a low-pass that
swells with a 6–10 s random wave period, foam (high-passed white) on the crest. Fire: brown-noise
roar with slow modulation plus Poisson crackles (14/s) of 1–4 ms high-passed noise and occasional
larger pops. Rain: band-limited white noise plus 40 droplets/s. Engine: saw plus 30 % pulse at the
firing frequency (34 Hz × pitch) with a sub sine at half rate, "putt" modulation, a band-passed
intake noise, soft clipping, and a low-pass at 280 + 900·pitch + 1400·throttle Hz; firing jitter
of 1.2 %. Skid: two resonant band-passes (Q 7 and 5) at 1.7 kHz × pitch with random wobble and
amplitude flutter, a squeal tone and low rumble. Volume and pitch changes are smoothed (40 ms),
start and stop fade (80/120 ms).

**Music** (`music.rs`, `inst.rs`). A style is data: tempo, bar length (16 or 12 sixteenths),
scale, candidate keys, chord progressions for the A section and the bridge, steps per chord,
16th and 8th swing, humanisation, drum patterns per track as strings (`X` 1.0, `x` 0.75,
`o` 0.45 velocity) with alternates and a fill bar, bass pattern, pad mode, arpeggio, melody
rhythm cells and register, an instrument patch per track, track levels and intensity thresholds.
Composition is seeded and builds a 16-bar loop: bars 1–8 play progression A twice, bars 9–12 the
bridge, bars 13–16 A again. The melody is motif based: a two-bar motif is a rhythm (cells drawn
from the style palette, last note held, a breath before the next phrase) plus a contour of scale
steps with leap probability and gap fill (a leap of a third or more is followed by a step back).
Phrases follow A A' B A'' | C C' A' A'' (A' re-rolls the ending, A'' ends on the tonic; sparse
styles play A, A', C, A'' with rests between for call and response). Each note is realised
against the chord under it: the pitch set is the chord tones plus scale tones that are not a
semitone above a chord tone (the classic avoid notes), strong beats snap to chord tones in the
direction of motion, phrase ends land on a non-root chord tone (open) or the tonic (closed).
The same motif over a different chord therefore sequences naturally. The counter track doubles
the lead an octave up. Bass follows the chord roots in a style pattern (sustain, halves,
root-fifth with approach notes, disco octaves, 8th or 16th pulses, syncopated lofi, waltz,
NES octaves, chromatic ostinato) with chromatic approach notes into the next chord. Pads are
voiced near a centre pitch by trying every inversion at five base positions and choosing the one
with the least total movement from the previous chord. Arpeggios run up, down, up-down, Alberti
or random over 3–6 chord tones at 32nd to 8th rates. Drums use the patterns, an alternate every
second bar, a fill in bars 8 and 16, a crash at bars 1 and 9, toms in fills; 16th swing delays
odd sixteenths, 8th swing delays the "and"; timing jitter and ±8 % velocity humanise everything
except the downbeat kick.

| style | tempo, metre, scale | harmony | instruments |
|---|---|---|---|
| upbeat | 124, 4/4, major | I–V–vi–IV family, bridge IV–V–vi | pulse+saw lead, octave disco bass (saw), offbeat saw stabs, 16th pluck arp, 909-style kick, clap, hats, shaker |
| chiptune | 150, 4/4, major | I–IV–V–I, I–vi–IV–V | NES set: 25 % pulse lead with delayed vibrato, 12.5 % pulse chord arpeggio at 32nds, triangle bass in octaves, LFSR noise drums, triangle kick |
| cozy | 96, 4/4, major, swung 8ths | IVmaj7–V7–iii7–vi7 (royal road), Imaj7–vi7–ii7–V7 | flute lead (sine, triangle, breath noise), FM e-piano Charleston comping, marimba Alberti arp, upright bass root-fifth, soft kick, rim, shaker |
| lofi | 80, 4/4, major with 7ths, 16th swing | ii7–V7–Imaj7–vi7 and relatives | mellow triangle lead (sparse), FM e-piano pads, round bass syncopated, boom kick, bit-crushed snare, swung hats; the bus is low-passed at 5.2 kHz with wow and flutter (±0.22 % at 0.53 Hz plus 5.9 Hz) and vinyl hiss and crackle |
| racing | 150, 4/4, natural minor | i–VI–VII–i, i–VII–VI–VII | detuned saw lead, saw bass in 8ths, supersaw pad, pluck arp, four-on-the-floor, 16th hats, open hats |
| tense | 96, 4/4, harmonic minor | i–bII, i–iv–i–V | dark saw pad, chromatic ostinato bass, staccato pizzicato 16ths, sparse pizzicato motif, heartbeat kick, ticking hats, woodblock, timpani |
| epic | 100, 4/4 half time, natural minor | i–VI–III–VII | brass lead with heroic leaps, choir counter, string pad and halves bass, spiccato 8ths, taiko, big snare on 3, toms, crashes |
| spooky | 108, 3/4 waltz, harmonic minor | i–iv–i–V, with dim and dim7 in the bridge | theremin lead (sine with wide vibrato), celesta arpeggios and counter, organ stabs on beats 2 and 3, pizzicato bass on 1, heartbeat, woodblock |
| boss | 168, 4/4, phrygian dominant | I–bII–I–vii, power chords | distorted saw lead, distorted 16th bass with octave accents, dark pad, 8th double kick, big snare, 16th hats, toms, crashes |
| calm | 72, 4/4, major, two bars per chord | Imaj7–IVmaj7, Iadd9–vi7–IVmaj7–Vsus4 | soft FM bell melody (sparse), warm pad, harp arpeggio, sub bass, a far shaker at high intensity |
| win / lose | stingers, 110 | C major fanfare / descending chromatic | brass triplet run to a held tonic over strings, timpani, crash and a celesta run / four brass "wah" notes over a dark pad and timpani |

The loop is seamless because the sequence is cyclic: voices and reverb tails simply continue
across the wrap; the measured step at the seam is within the normal sample-to-sample range of
the music. **Intensity** (0..1, default 0.8) fades whole tracks in and out with a smoothstep over
0.12 around each track's threshold, smoothed over about 1.4 s, so a change is never abrupt:
at 0 only the pad (and the bass in chiptune) plays; bass from about 0.1, kick 0.3, snare 0.4,
lead 0.45, hats 0.5, crash 0.6, arp 0.65, perc 0.7, open hats 0.75, counter melody 0.9 (each
style tunes these). A new style crossfades: the old music fades out over 1.6 s with an
equal-power curve while the new one fades in over 0.8 s; a stinger cuts the old music in 0.35 s.

**Mixer** (`mixer.rs`). 64 sfx voice slots, at most 32 sounding; a preset over its own instance
limit (1–5) fades its oldest instance in 10 ms; over 32, the voice with the lowest
`priority × 10 + level × 4 − age × 0.5` fades in 8 ms. Music has its own 56 voices per player
(mono tracks release their previous note; a closed hat chokes the open hat). Buses: sfx, music,
reverb send (an 8-line feedback delay network with Hadamard mixing, 1.8 s RT60, 6.5 kHz damping,
18 ms pre-delay, four input diffusers, 180 Hz high-pass on the send) and a tempo-synced ping-pong
delay (feedback 0.32, 250 Hz–3.5 kHz in the loop). Important sfx (explosions, stingers,
countdown, level_up, death, ...) duck the music by 2–9 dB for 70 % of their length (20 ms attack,
450 ms release). Master: 12 Hz DC blocker, gentle compressor (−12 dBFS threshold, 2.5:1, 8 dB
knee, 4 ms/150 ms), master volume, then a 1.5 ms look-ahead brickwall limiter at −1 dBFS
(running minimum of the required gain over the window, held release, box-filter smoothing over
the window, so the output provably never exceeds the ceiling), and a final clamp that is counted
in `stats.clipped` and has never fired. `stats` also records peak, limiter gain reduction, voice
counts, steals and the largest output at any voice's first and last sample.

**Loudness.** Presets are loudness matched by measurement, not by hand: `examples/render_all.rs
--calibrate` measures every sfx (EBU R128 maximum momentary loudness, mean of four seeds),
every loop (integrated), every music style (integrated at intensity 0.8) through the full mixer
and iterates gain trims until each is within 0.3 dB of its target, then balances the music:
for each style it renders every track solo and moves the track level until its loudness relative
to the full mix matches a role target (lead −6 LU, bass −8, kick −9, pad −10, snare −11, arp −13,
counter −13, hats −18, perc −19, with per-style intent: calm and tense lead with the pad, epic
with taiko and strings, lofi with the e-piano). The results are written to `src/trims.rs`.
Targets: ui −25 LUFS-M, foley −26, move −22, world −21, signal −20, pickup −19, combat −18,
reward −17, stinger −16, big −14; ambient loops −28 to −32 LUFS-I, engine −22, skid −23; music
−19 LUFS-I at default intensity and music volume 0.85.

**Analysis** (`analysis.rs`) is part of the crate so clips and tests can use it: K-weighted
momentary/short-term/integrated loudness with BS.1770 gating (coefficients derived for any
sample rate as in libebur128), peak, DC over active samples, duration above a level, onset and
offset clicks from and to silence, sample-step quantiles, radix-2 FFT, STFT, spectral centroid,
band energy fraction, spectral flatness, peak-frequency track, and a spectrogram image
(log-frequency 30 Hz–20 kHz, 90 dB inferno colour map, waveform strip on top).

**Native output** (feature `device`): `device::AudioOut::open()` opens the default cpal 0.18
output (f32, i16, i32, u16 or f64; mono or any channel count), owns a `Mixer` on the audio
thread and feeds it from a lock-free single-producer single-consumer ring (`ring.rs`, 2048
commands, `send` never blocks and counts drops). The callback drains the ring, then renders.

**Web.** The mixer runs inside an AudioWorklet as its own tiny wasm module with no imports:
`cargo build -p playset-audio --example worklet --target wasm32-unknown-unknown --profile wasm`
produces `worklet.wasm` exporting `psa_init(rate, seed)`, `psa_cmd_buf(len)`, `psa_cmd(len)`,
`psa_render(frames) -> *const f32` (planar L then R) and `psa_peak()`. Commands travel as text
lines (`text.rs`: `sfx coin 1 1 0`, `music lofi 0 - 7`, `loop 3 engine 0.8 1.5`, ...), one
`postMessage` per frame. `web/playset-audio-worklet.js` is the processor and
`web/playset-audio-host.js` creates the context on the first user gesture, loads the processor
from a Blob URL (works inside a single-file HTML export) and queues music and loop commands
(not one-shots) until audio is allowed. The main-thread alternative, `Mixer::render_planar` into
`AudioBuffer`s scheduled ahead, also works but glitches when the main thread stalls; the worklet
does not.

**Offline.** `offline::render_timeline(rate, seconds, &[(t, AudioCmd)])` and `render_wav` give
interleaved float or a 16-bit WAV (TPDF dither) for clips and previews; commands are applied at
sample-exact times.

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

Novice means a first-time human, so on top of that:

- Motor lag: what the bot decides reaches the game later (novice 133 ms, good 83 ms, expert
  33 ms), through the same `Pilot` that `playset clip --skill` uses, so a clip shows the run the
  report describes. Pointer bots skip it. Races keep a 150 ms tracking lag for novice: the racing
  line already encodes the turns, and steering along a visible line is faster than reacting to a
  surprise.
- Steering wobble and overshoot: an Ornstein-Uhlenbeck heading error (novice 9 degrees, good 3,
  expert 0.5) and a higher controller gain (1.6, 1.2, 1.0), so corrections overshoot.
- Look-ahead limited to the game camera: a novice only brakes for a turn or sets up a jump after
  that point has been inside the camera frustum for its reaction time. Good and expert players
  know the course.
- Late braking: the novice plans braking with 1.8 times the deceleration the controller has, so it
  enters turns too fast.
- Learning: after a fall a platformer novice jumps 0.3 m earlier, up to 0.9 m; jumps also lead by
  the motor lag (fully for good and expert, half for novice).
- A first look: outside races the novice touches nothing for the first 1.5 to 3.5 s of unfrozen
  time (`novice_first_look`, 2.5 s on average, drawn from the run's seed), the time a person spends
  reading the controls hint. A fixed wait shifted all eight novice runs into the same phase of a
  moving platform: Fox Sky Hop's novice fell from 6/8 to 2/8 with 2.5 s for everyone and is 5/8
  with the spread. A game that drains
  fuel or health from the first frame used to pass with every novice winning; now it shows in the
  win rates (`the_novice_waits_before_its_first_input`). Pointer, idle and explorer bots and races,
  whose countdown already gives that time, are unchanged.

Every death after more than 0.35 s in the air is an edge fall: where the player left the ground,
its speed and heading, whether it was hit in the second before, and how long that edge point had
been in the camera view. `falls_here` clusters the novice edge falls (6 m), compares them with good
and expert, measures the turn of the winning paths through that point (9 m before and after) and
the drop before it, and says "bend", "edge" or, when a jump or drop link leaves there and no
walking route connects the two sides, "misses the jump" with the gap. The fix follows: widen the
bend or add a rail on its outside, flatten the drop, raise the follow camera when the edge shows
less than 0.8 s ahead, or shorten the gap.

#### Bots

- Surfaces come from the real colliders, not their boxes. After load each static is sampled with a
  grid of downward rays (about a sixteenth of its longest side, 0.5-4 m, finer for thin bodies, for
  scenes up to 600 statics); a ray counts only when the
  first world-group hit is that body. A level top that fills its box stays one box surface; a
  level top that fills at least 75 % but misses all four corners is round (an ellipse in the box,
  used for gaps, clamps and contact points); anything else becomes tiles, one per walkable sample
  (normal y at least 0.57, about 55 degrees) with its height, gradient and uphill direction. A
  static whose top is hidden under other bodies gets no surface. Tiles of one body link only by
  walking; walking allows a rise of 0.4 m plus the slope times each tile's half diagonal, and
  stepping down onto or off a slope by up to 0.6 m more. Tiles near an edge cost more (4x, 2x,
  1.3x for the three outer rings), and jump and drop links pay for take-off or landing away from
  the body's centre line, so paths keep to the middle of a track and leave a kicker straight.
  Nobody jumps up onto a slope from its side. A jump off a tile that rises toward the target adds
  the ramp's launch (v sin a up, v cos a forward at the run speed) to the ballistic reach, which is
  how kickers work. A target resting on a higher surface is not touchable from the floor under it.
  A top narrower than the player can stand on is not a route: each tile knows the run of hits
  through it along x and z, and a tile (or a level box) under 0.9 of a marble's width, or under
  half a walker's width (at least 0.25 m), stays out of the nav. Without this the rail tops of a
  railed track were surfaces, the path from a bend pad went along the rail, and the marble
  pushed into the rail end (sky-marble: 11 of 24 runs stuck at the checkpoint gate, expert wins
  taking 42-59 s instead of 20 s). The obstacle grid keeps those tiles.
- Movers. Kinematic bodies that are not the player, enemies, hazards, pickups or goals, and are
  wide enough to stand on, are surveyed after load: the game runs 12 s idle with the same seed and
  tunables, and each one's position is sampled every 0.1 s. Bodies that move more than 0.3 m become
  movers with a track and a period (the first lag whose mean position error is under 3 % of the
  amplitude plus 2 cm; none for one-shot paths). Each mover is one nav node with no fixed place. For
  every sample over one period its top is a temporary surface, and the ordinary link test runs
  between it and every fixed surface; the best boarding and alighting link per fixed surface (walk
  before jump, then cost) becomes a `Ride` edge that remembers the mover's top centre at that
  moment (the station) and whether it needs a hop. Ride edges cost their length plus half a period
  at run speed. The platformer bot walks to the boarding point and stands; when the mover's top is
  within 0.35 m in height and 0.6 m sideways of the station it steps or hops to the same spot on
  the moving top, keeps to the middle while riding, and gets off when the alighting station comes
  round. Waiting does not count as a stall for up to three periods plus 4 s. A novice sees other
  bodies late but knows where it stands, so standing on a mover accepts the delayed top up to 1.5 m
  below the feet when no fixed surface is under them. A 5 s tween lift up to a ledge out of jump
  reach went from 0/8 to 8/8 at every skill; a 3 s ferry over a 14 m gap is 7/8/8.
  The obstacle grid uses the same tiles. Bodies count only after the first step in the physics
  query pipeline, so sampling uses the pending-aware filtered ray cast.
  The surface a bot stands on is any surface within 0.45 m sideways whose top is between 0.35 m
  above and 1.5 m below the feet; the closest top wins, and tops within 0.05 m of each other go to
  the one nearest sideways (zero when the feet are over it). Without that tie-break a sampled
  top of 0.6 m tiles answered the first tile in the list, behind the feet, and the bot walked
  back to the end of its last walk edge and forward again at the rim of a floating island (lead's
  two islands, radius 4 and 3, 1.9 m apart and 0.8 m up: good and expert 0/4, now 8/8 at every
  skill in `island_hop.js`). sky-marble and sky-kicker went from 7/7/8 to 8/8/8 with it.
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
  toward the waypoint, capped by the distance to the next edge, minus current velocity). It aims at
  the farthest path point it can reach in a straight line (within 0.8 m of every point between),
  plans the speed for the turn after it from the turn angle, goes full speed into a jump link,
  takes the speed a drop needs, and presses jump when it reaches the take-off line of a jump link.
  The platformer walks the same straight runs of walk links.
- Twin-stick: moves by weighted repulsion from enemies and walls (kiting) and attraction to
  pickups when nothing is close, aims at the nearest enemy with lead, fires when the aim error is
  small.
- Top-down grid: the body is the controller capsule (the smaller half extent, times 1.2), not the
  visual box, which a held sword made 1.7 m wide. Flat statics block the cells whose centre is
  inside their inflated box; other statics (pillars, braziers, doors) are tested against their real
  collider at body height, not against slabs under their tops. A blocker that is destroyed or
  moved in the current frame stops blocking, targets the player cannot walk up to are not chosen,
  a path to a solid ends at the nearest cell on the player's side, and with the goal cut off the
  bot goes to the interactable nearest to it (the locked door), after three presses leaning into
  it for a moment. Picking something up makes it try every interactable again. dungeon-key:
  0/0/0 to 8/8/8 (seeds 1-8), runs stuck on walls 24 of 28 to 0. Twin-stick keeps the old grid.
- Top-down interact: grid A* over the obstacle footprint to each interactable (tags `interact`,
  `npc`, `switch`, `lever`, `chest`, `door`, `key`), presses action in range, then goes to the goal.
  With a `weapon` (the observation carries the player's weapon: kind, reach, arc, cooldown and
  whether it can swing now) it fights: the nearest enemy that has health and is within 5 m of
  the player's edge, or any such enemy once nothing else is left to do, is the target. Out of reach
  it walks the grid path (straight in under 2.5 m); in reach (gap under reach minus 0.15 m) it
  pushes the stick toward the enemy at 0.3 to turn and face it, and presses Space for one frame
  when the enemy is inside the arc less 15 degrees, the weapon is ready and the skill's decide
  time has passed since the enemy came into reach (4, 10, 20 frames). Swings count as progress, so
  a long fight is not a stall. An armed top-down player keeps this bot even when there are enemies
  and no interactables (unarmed, that game goes to the twin-stick bot). `melee_room.js` (clear
  five chasing skeletons) and `melee_guard.js` (two guards in a gap before the exit) are 8/8 at
  every skill; novices lose a life on the way.
- Pointer: projects build spots and targets through the game camera and clicks them (tower
  defense, clickers), with click error and a click rate per skill. A game is a pointer game when
  it has build spots or targets at load, or no controlled player and a `g.onClick` handler (the
  rule `Core::player_controls` uses for the "Mouse point and click" hint). Bunny Bop tags its
  bunnies `target` only once they pop up, so before the second rule `check` and `playtest`
  called it a game with no player and reported `no_player` as an error on every run;
  `click_game_with_no_player_body_passes_check` checks it with the gallery file.
- Flyer: flies through pickups and rings in course order, then the goal. A ring is anything the
  game counts on touch: entities tagged `pickup` or `coin`, plus every tag the script's
  `onTouch("tag", ...)` handlers use that is not a role tag and whose handler does not lose,
  damage, kill or respawn (canyon-flyer's invisible `ring` spheres); the handler is read to its
  closing brace, since a later `g.countdown(50, () => g.lose(...))` line had made the starter's
  `ring` look harmful. A target the plane has come within its own radius of counts as passed, so
  rings a game keeps after a pass (the flyer starter recolours them) are not flown again. The next
  target is the
  nearest known one, with targets behind the plane inside two turning circles costing half a
  circle more. With tagged goals present, only tagged entities count as goals: a decorative `flag`
  prop next to canyon-flyer's invisible goal block had kept every run circling the flag for 60 s.
  Rings are lined up: when the target itself is thin (smallest side under half the largest,
  largest under 40 m), or a thin static holds it, the thin axis is the ring's axis, and the bot aims at a point on that
  axis 0.4 of the distance out (at most 10 m) on its own side, so it comes through square. It
  then holds the axis until it is a wing half-span plus 0.6 m past the ring plane, for at most
  1 s: the trigger sphere fires about 4 m before the ring, and pulling up at once clipped the
  torus. Steering is checked with a 1.6 s forward simulation of the flyer controller (turn rate
  from the controller, pitch rate 1.3 rad/s, pitch limit 55 degrees, speed recovering toward
  cruise at 10 m/s2) in 0.1 s steps. The obstacles are flat statics and ring tori as boxes,
  padded by the plane's half extents plus 0.6 m per axis, and a heightmap of every other static
  built once from the surface tiles, dilated by the same pad. The floor counts too. Axis-aligned
  boxes were not enough: a mesa's box reached 50 m into canyon-flyer's corridor and a cliff's
  16 m. When the tracked path hits something within the horizon, 20 fixed stick settings (turn 0,
  ±0.5, ±1 by climb 1, 0.5, 0, -0.5) are flown too, and the one that survives longest, then ends
  nearest the aim, is taken. Below 40 % of cruise speed (pinned against a wall), it turns toward
  the lowest terrain 8 m away and climbs. Skill works as for the others: a target is known only
  after it has been in the camera view for the reaction time (experts know the course), steering
  wanders by the skill's sigma, gain scales the corrections, and experts boost on long straight
  legs. canyon-flyer: 24 of 24 runs thread all 12 rings (28.5-30.5 s). `flyer_rings.js` has
  oblique rings, a pillar and a 15 m ridge 16 m after a low ring: 8/8 at every skill, 5/5 rings.
  The flyer starter: 24 of 24 runs take all 9 rings. Each run line in the JSON now carries the
  game score, so "is 12/12 possible" is answered by the run list.
  Bot kinds keep their order in the enum and the flyer was added last, because a run's random
  seed mixes in the bot's index: inserting it earlier moved the kart novices from 6/8 to 4/8.
  In flyer games `camera_sky` counts only stretches of 3 s or more, and not the explorer's: a
  chase camera behind a plane climbing over a ridge shows only sky for a moment, which is ordinary
  flight (flyer_rings flagged 21 of 28 runs before).
  Goal flights (no rings): in a world with neither a ground nor a terrain there is no floor, so
  the bot does not take the lowest static top for one (the space station in space-run made it
  climb 14 m over the field). Anything that floats (more than a wing span above the ground or
  terrain, or with neither under it) is a box, not a heightmap column; terrain is sampled 128 by
  128 into the heightmap. Sensor hazards and kinematic bodies are boxes read from the current
  frame, stretched 0.5 s along their velocity. With a tagged goal, a plain pickup (not thin, not
  a touch tag) is taken only when it is within 41 degrees of the way to the goal and nearer than
  the goal; if the bot reaches the goal and has not won, it goes back for all of them. Flyers
  never stand, so `falls_here` is not reported for them. space-run: 0/0/0 to 8/8/8 (novice, good,
  expert of 8, seeds 1-8); `flyer_goal.js` 0/0/0 to 7/8/8.
- Explorer: random held directions and buttons biased toward the least visited cells; finds
  crashes, NaNs, stuck spots and falls out of the world. When the camera follows the player it
  also plays like a first-timer: a quarter of its choices walk back toward the camera (S for
  0.6-2 s, then S+A or S+D for 0.8-2.5 s), and three in ten pick the nearest unvisited obstacle
  within 20 m (a static at least 0.5 m tall and 0.6 m across) and walk one lap around it,
  hugging it 0.25 m off its box, giving up after 14 s or 2.5 s without moving 1 m. Those are the
  moves that put a follow camera into walls and hair; the main bots walk forward and never do
  them. In games without a follow camera it makes the same random draws as before.
- Camera probe (every 0.1 s in every run, and in check's walks): the eye is inside a solid when a
  0.1 m sphere (the near plane) at the eye overlaps any visible non-sensor collider other than the
  player's own (static, moving or dynamic), or terrain; it is too close when a follow, chase or
  top-down camera on the player is within 1.2 m of the point the camera arm pivots on (the
  player's head). The camera arm pulls the eye in toward that point when a solid at least 2.2 m
  across blocks the view, down to 0.25 m, and the frame is then the player's hair: in
  lantern-village 16 of 28 runs had it (0.4 m from the head) walking past houses and the market
  stall, and the twin-stick starter's explorer pressed into an arena corner looked at the top of
  the robot's head for 23 s. Each stretch of 0.3 s or more becomes `camera_inside` with the
  position, the distance, whether the arm was pulled in, and the keys held, as "S for 1.9 s,
  then S+A for 0.3 s". Check walks S, A, D, W, S+A and S+D from the start (six loads; lanterns
  check 1.8 s). Goldens: `camera_tight.js`, a follow camera at distance 0.6 and height 0.2, is
  reported in 28 of 28 runs at 0.1 m with a fix to follow from further away; `camera_head.js`, a
  wall just behind a hero whose camera does not turn, used to be pulled to 0.4 m and since the
  lifting arm (fa1623d) is not, and the test now holds that it stays clear of the head.
- Controls probe (`controls.rs`, inside check): reads the controls the player is told about and
  presses each one. Claims come from every text on screen at the title (the controller's hint
  line, the goal) and right after start (banners, `g.ui.text`), then from every string literal in
  the script, so a hint shown later is read too. A text is cut at `·`, `|`, `,`, `;`, double
  spaces and dashes; a piece with a key (`WASD`, `W/S`, `Space`, `Shift`, `Click`, or a capital
  letter first in the piece or after press, hold, tap, with or use) and a measurable verb becomes
  claims, and "W/S climb and dive" pairs keys and verbs in order. The first claims come from
  `Core::player_controls()`, the rows the engine itself shows on the title and in the browser bar
  (see the controls hint table below), so a row that goes wrong for a game is reported even when
  the title is skipped. Measured verbs: move, steer, climb, dive, jump, hop, boost (dash, sprint),
  slow, gas, brake, fire, swing; use, action, aim and drift are not measured. The game loads once with its title, Space starts it, and the bot waits
  until the player is unfrozen and grounded (or flying). Then it holds, 0.7 s each with 0.4 s
  of rest between: nothing, Space, Click, E, Shift, W, S, A, D, W, W+Shift, W, W+Space, W+A, W+D,
  plus any other letter claimed alone and with W. The keys that do not move come first, while
  the player still stands at the start; a platformer, marble or twin-stick player walks back to
  where it started before each hold, since the skeleton siege arena's wall stopped W+Shift
  dead (0 m/s, so "Shift dash" read as slowing by 6.9 m/s). A hold in which the player is hit,
  dies, wins or loses is thrown away. Verdicts: climb and dive need 0.5 m of altitude
  against holding nothing; jump 0.3 m of rise, hop 0.05 m (a kart's Space hop lifts it 0.1 m);
  move 0.4 m that way, or a 1 m/s velocity change that way (a rolling marble braking with S still
  moves forward), and "WASD move" fails only when fewer than two of W, A, S and D move the player
  (a twin-stick robot pinned in a corner by skeletons moves on two keys, not four); steer 8 degrees of facing or 0.4 m
  sideways, with W held when standing still (a kart does not turn at rest); boost and slow
  compare the speed gained during W+key with W alone just before (a margin of 6 % of the speed or
  0.5 m/s; the canyon plane's Space boost adds 1.6 m/s to about 27), since segments start at
  different speeds; fire needs a spawned entity, swing a weapon
  that stops being ready. A failed claim names the key that did it: "the hint "Space climb" (on
  screen) says Space climbs, but Space changed the altitude by 0.0 m while W raised it by 4.2 m".
  The game ending reloads it, at most three times. All starters and the gallery pass; the golden
  `flyer_wrong_hint.js` carries the canyon's old hint and gets both mismatches. It adds about
  0.2 s to check (canyon-flyer 2.8 to 3.0 s). `melee_room.js` holds that the armed top-down row
  ("Space swing") passes.
- Controls hint table (`playset_core::hud::control_hints(ctrl, armed)`): one list of rows
  `{input, keys, label}` per controller, with the player's weapon deciding the top-down row. The
  title line joins "keys label" with three spaces ("W/S climb and dive   A/D steer   Space
  boost   Shift slow"; "WASD move   Space swing   E use" for an armed top-down hero, "WASD move   E
  use" without a weapon). `control_labels` turns the same rows into the browser's pairs: `kind`,
  then for each of move, jump, fire, action, alt and pointer the labels of that input joined with ", "
  (flyer move "climb and dive, steer"), which `Runtime::controls()` writes as the JSON object
  `host.js` already reads, keys and all. Rows with an input the page has no key label for (aim)
  show only on the title line. The kart row gained "Space hop" on the title line, which the
  browser bar had and the title lacked. A core test holds that every row's keys are the keys the
  page shows for its input.
- Script: `g.bot(obs)` from the game, run at scale with the same delay and noise.

The main bot is chosen from the player's controller; `--bot` overrides it.

#### Findings

Each finding has a severity (error, warning, info), a code, a message with coordinates and
numbers, the evidence (which runs, seeds, skills) and a fix. Codes: `script_error`, `nan`,
`no_player`, `no_goal`, `unbeatable`, `too_hard`, `too_easy`, `unreachable`, `never_taken`,
`stuck`, `fell_out`, `falls_here`, `loss_cluster`, `boring`, `idle`, `difficulty_spike`, `enemies_never_reach`,
`impossible_corner`, `entity_leak`, `slow_step`, `camera_far`, `camera_close`, `goal_overshoot`,
`lose_at_start`, plus the static `check` codes.

`lose_at_start`: `check` lets an idle player stand for at least 8 s (`IDLE_CHECK_S`); a loss in
that time is reported with its message, because a first-time player reads the controls before
touching anything. Red Canyon Run lost to "Out of fuel" at 5.7 s with no input.

`goal_overshoot` (flyers): `check` steers past the first goal on each side, 6 m clear of its box
with boost held, and keeps going. If the player gets 15 m beyond the goal and the game is still
playing 6 s later, nothing ends the run, turns the player back or shows the way back, which is the
soft-lock the critique found in Starhopper (`flying_past_the_goal_with_nothing_happening_is_reported`,
`a_game_that_ends_the_run_past_the_goal_is_not_reported`).

Open space is not sky. In a world with the `space` sky (`Environment::deep_space`) the camera
probe never counts a view with no collider hit as "only sky", and the rendered `check` frame
skips `mostly_sky`; instead it measures the mean brightness of the pixels that differ from the
empty sky (`media::masked_mean_luma`) and reports `frame_dark` below 0.14, dark rocks on a dark
sky. The space preset's ambient went from 0.25 to 0.4 for the same reason.

The static names check takes the g.* list from the prelude itself (`check::g_api` parses the
`const g = {` block of `prelude.js`) and the spawn options from `playset_core::spawn::SPAWN_OPTS`,
so a call the guide documents can no longer be reported as unknown; colours accept every name
`Val::color` accepts, CSS names included. `tests/guide.rs` runs every ```js block of AGENTS.md
through the static check and loads every documented backdrop.

Fixes are computed where possible. A tunable declared with `g.tune` is swept over its range
(coarse grid, then bisection) with novice and expert runs, and the report names the value that
puts novice in 40-80 % and expert at 90 % or more. For an unreachable target the run is repeated
with larger physics overrides (jump height, speed), bisected, and the report says the smallest
value at which a bot actually takes it. Otherwise the fix names the entity, its spawn line and
the geometric change (for example "lower it by 1.5 m").

#### Framing: camera_far and camera_close

`framing.rs` measures how tall the player and the enemies look in the game camera. The height is
the vertical extent, as a fraction of the view height, of the entity's real mesh vertices posed the
way the renderer poses them (world matrix, part transform, skeleton pose from the same animation
state), projected with the frame camera (perspective or orthographic). Without mesh access (the mock
sim) it falls back to the eight corners of the entity box, which overstates a character seen from
above by about 2x because the box adds height and depth. Only enemies within 1.5 times the
camera-to-player distance count, so a far slime down a follow camera's corridor is not "too small".

`check` stands still for 3 s after its first 75 steps and takes the median of samples every 15
steps; `playtest` samples the main bot runs every 60 steps after the first second. Thresholds: the
player under 1/14 of the view or the median enemy under 1/25 is `camera_far`; the player over 1/3
is `camera_close`. Sizes are reported in pixels of a 720 px view. Far-view genres (`topdown`,
`twinstick`) are held higher, because a gallery page shows a game about 467 px tall: the goals are
1/8 for the player (58 px there) and 1/14 for enemies (33 px), and `camera_far` fires below 0.9 of
either (`framing::goals`).

The fix is measured, not guessed. The `g.camera.<rig>(...)` call is found in the source; its
height and distance (or the measured eye offset when the script leaves them at the default) are
scaled by the size ratio, the game is loaded with a line-1 prefix that wraps that `g.camera` method
to force the new values, the player is measured again after 1.5 s idle, and up to two secant steps
bring it within 8 % of the goal (1/10 for the player, larger when enemies would stay under 1/18,
1/8 and 1/14 for far-view genres;
1/5 for a close camera). The fix is the rewritten call with the other options kept, for example
`line 12: g.camera.topdown(player, { height: 10, distance: 4 })  (now height 22, distance 8.5;
measured with that camera: the robot 70 px, 1/10 of the view, skeletons about 1/10)`. Scaling
both keeps the camera pitch. A `g.camera.fixed` eye gets a distance to move it, an orthographic
view a new view height, a game without a camera call an estimated `g.camera.<rig>` line. When the
player is fine and only enemies are small, the fix is a `size:` on the enemy's spawn line instead.

The kart chase rig sits 4.4 m behind and 1.9 m above the kart (`KART_CHASE_DIST`,
`KART_CHASE_HEIGHT`; it was 3.6 and 1.6, which put the starter's kart at 29 to 37 % of the view,
over its own `camera_close` line). Every starter must pass its own framing rules
(`starters_meet_their_own_framing_rules`).

`shot` appends the same measure for the game camera to its summary line, for example `game
camera: robot 34 px tall (1/21 of the view), skeletons 39 px (1/19, 2 in view): camera_far (robot
under 1/14), playset check gives the camera fix`.

#### Media

Shots render one `Frame` offscreen after N steps driven by a bot or given inputs; `--angle`
replaces the game camera by a framing computed from the scene bounds (top, side, front, three
quarter, or several at once). Clips capture every few steps. The GIF gives every frame its own
255-colour palette, built only from the pixels that frame changes (median cut, then a few k-means
passes in a perceptual colour space), and maps them through a 64x64x64 cache with half-strength
ordered dithering (stable between frames, unlike error diffusion). A pixel is rewritten when a channel moved more than 3 levels from the
value last written; otherwise it stays transparent and the frame only covers the changed
rectangle. Small drifts left faint copies of faded banners, so each frame also rewrites one band
of 8-pixel rows exactly, and every pixel is refreshed once every 15 frames. Above 3 MB the
encoder raises the threshold to 8 and 14 levels, then keeps every second frame, then scales the
frames down, and the clip summary says which. Canyon-flyer at 640x360 and 15 fps: 9.1 MB for
8 s before, 2.9 MB now, 3.6 levels mean difference from an MP4 of the same frames. The contact
sheet is cut from the raw frames, never from the GIF, so colours on it are what `shot` shows. MP4
goes through `ffmpeg` when it exists, with the game's audio rendered offline by `playset-audio`
into a WAV. Every clip also writes a contact sheet PNG (3x2 frames with timestamps), because
agents see images, not video.

#### MCP

JSON-RPC 2.0 over stdio, protocol versions 2025-11-25, 2025-06-18, 2025-03-26 and 2024-11-05.
Tools take a game path. An agent with its own file tools writes the game with them; a client
that only has the Playset server uses `read_file`, `write_file` and `edit_file`.

Every tool reads and writes only inside the folder the server runs in. `mcp::confine` resolves a
path one component at a time from the canonical working folder (or from `/` for an absolute
path): each existing prefix is canonicalised, so a symlink is followed to where it really points
before the next component, `..` pops, and the walk fails as soon as it leaves the folder (an
ancestor of the folder is allowed in the middle of a walk only so that `games/../x` works). Game
tools take only `.js` files that exist; `out` arguments must end in their own extension (`.png`
for screenshots, `.gif` or `.mp4` for clips, `.html` for exports), may not be folders, and
`export_web` refuses to replace an existing file that is not a Playset export (it looks for the
`ps-wasm` script tag). Before this, `export_web` overwrote a file outside the folder and `check`
echoed a line of an outside file in its parse error. `no_tool_reaches_outside_the_game_folder`
calls every tool with `..`, absolute paths, symlinked folders, a symlinked file and
`deeplink/../x`, and checks that every call fails, no secret appears in any reply, and the outside
folder is byte-identical afterwards. Every tool returns text first (the report) and images after it, inline
as base64 PNG. No result carries `structuredContent`: Claude Code shows it to the model in place
of the text blocks, whether or not an image comes with it. That hid the readable playtest report,
made `new_game` and `read_file` return only a path and a line count, and turned the `check`,
`screenshot` and `clip` reports into raw JSON next to their images.

| Tool | Does |
|---|---|
| `guide` | AGENTS.md found next to the game, the working directory or the binary (or `PLAYSET_GUIDE`); otherwise a short built-in guide generated from the prelude's API and the engine's name lists |
| `new_game` | writes one of seven starters (platformer, kart, marble, twinstick, topdown, pointer, flyer) and returns its source; refuses to overwrite unless asked |
| `read_file`, `write_file`, `edit_file` | numbered lines with offset and limit; whole-file write that creates folders; exact-text replace that must match once unless `replace_all` |
| `check` | static names check, load, spawn checks, 5 s of bot play (8 s standing still), a flyer overshoot probe, plus one rendered frame at 1 s: nearly black, blown out, mostly sky (frame with and without instances differ on under 15 % of pixels), player off screen; returns the frame |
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
`wasm-opt -Oz` (binaryen 133 via the `wasm-opt` crate on Linux, Homebrew 134 on macOS). It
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
bar, and a pause veil when the tab was hidden or pointer lock was lost. The
error overlay names the kind (script error, engine error), the message, `game.js, line L, column
C` and five source lines with the failing one marked; panics in Rust reach it through a panic
hook. Fonts are the system stack (`ui-rounded`/SF Rounded on Apple, Noto or Segoe elsewhere), so
the page ships no font files.

**Controls hint.** The pill sits above the game's own bottom HUD: every 8 frames the host asks the
runtime for `hud_bottom()`, the height of the HUD items anchored to the bottom edge
(`playset_render::bottom_band`), and moves the pill 10 px above it. Red Canyon Run's fuel bar used
to sit under it. The pill fades 1.5 s after the first key or click and after 6 s at most.
`g.title(name, { controls: "A/D aim, W/S power, Space putt" })` replaces the hint built from the
player's controller, on the title card, the native title screen and the pill
(`hud::custom_control_parts` splits on commas into keys and label), so a game whose controls are
its own (the critique's mini-golf) no longer shows "WASD move".

**Built-in HUD first.** Score, health, lives, timer and the race block are laid out first, and
the game's own `g.ui` items anchored top-left, top or top-right move down as one group, keeping
their spacing, until the highest clears the built-in block by 8 px (`hud::below_builtin`). Bunny
Bop's "Carrots 7 / 15" at `y: 50` used to sit across the "Bopped" number. The built-in health bar
has a "HEALTH" label.

**Input.** One packed `Float32Array` of 14 numbers and a key string per step become
`playset_scene::Input` (`crates/playset-web/src/input.rs`, unit-tested):
- move: WASD or arrows; `move_dir[1] > 0` is forward. Diagonals are normalised.
- jump Space; fire left mouse button or F; action E; alt Shift or right mouse button; pause Esc or P.
- `pointer` is the mouse position in [0, 1] from the top-left corner (core's `pointer_ray`
  convention), `pointer_down` the left button, held for at least 50 ms after it goes down and
  until one simulation step has read it, whichever is later. A trackpad tap or a scripted click
  sends down and up within one frame; before the latch the core never saw the button down, and
  `g.onClick` games ignored those clicks. The step rule covers frames longer than 50 ms (a slow
  phone at 15 fps), where a time-only latch expired before the next step. The step that first
  reads a press gets the pointer position from the moment the button went down, so a click lands
  where it was made even when the mouse moves on before that step; a flick-and-click in Bunny Bop
  used to cast its ray from wherever the cursor had gone and miss.
- `keys` holds layout-independent lowercase names from `KeyboardEvent.code` (`w`, `e`, `1`,
  `space`, `arrowup`, `shift`), which is what `Core::key_down` compares.
- Gamepad (standard mapping): left stick or d-pad move, right stick `aim` (with `aim_active`),
  A jump, B action, X or RT fire, Y, bumpers or LT alt, Start pause; radial dead zone 0.15.
- Touch: the first touch shows a floating stick on the left half (radius 56 px) and round buttons
  on the right for the actions the game declares, jump largest. A pointer game (controls `kind`
  `pointer`) gets no stick or buttons, on the first tap or at Play on a coarse pointer: a tap is a
  click at that spot. Before this the Play tap on a phone showed the stick, whose zone took every
  tap on the left half of the screen. The sound and fullscreen pill stays visible there, since no
  mouse movement can wake it from idle.
- The loading screen fades to opacity 0 and stops taking the pointer, its logo, bar and text
  included. `.layer>*` sets `pointer-events: auto` on every layer's children, so before this the
  invisible bar and text swallowed clicks in a band across the middle of the screen for the whole
  game: in Bunny Bop the title click there and the centre holes never registered.
- The title card and the pause screen take the pointer across the whole screen, so a click
  anywhere on them plays or resumes, as their pointer cursor and "Click to play" promise. As
  plain layers only their text and button took clicks; the rest fell through to the canvas.
  `web/test/harness.js` samples 45 points after Play and prints any that hit something other
  than the canvas, the corner pill or the touch controls.
Arrow keys, Space and Tab do not scroll the page; focus loss releases every key.

**Controls hint.** From `Runtime::controls()`, which turns `Core::player_controls()` into labels
per input (platformer move/jump, kart gas and brake, steer, drift, hop, marble roll/jump,
twinstick move/fire/dash, topdown move/use or swing, flyer climb and dive, steer, boost, slow).
A game with no controlled player and a `g.onClick` handler is a pointer game: kind `pointer` and
one row "Mouse point and click" ("Tap to play" on touch). Before that row existed the page fell
back to "WASD move, Space jump" on click games. The same labels name the touch buttons.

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
browser's own frame rate in that environment is known. We ran it on a Linux server with an
RTX 3070 and on an M4 Max Mac with Chrome for Testing headless (Metal).
Profiles: `linux-vulkan` (`--enable-unsafe-webgpu --enable-features=Vulkan,VulkanFromANGLE,
DefaultANGLEVulkan --use-vulkan=native --use-angle=vulkan --ignore-gpu-blocklist
--disable-vulkan-surface --disable-gpu-sandbox`): WebGPU and WebGL2 both run on the RTX 3070, but
headless frame pacing on the shared server is uneven (an empty page measures 21 to 57 fps) and page
screenshots come back fully transparent, so there trust the canvas readback and read fps
against the baseline; `linux-vulkan-uncapped` adds `--disable-gpu-vsync --disable-frame-rate-limit`
to measure throughput; `linux-swiftshader` is software WebGL2; `linux-swiftshader-webgpu`
(`--use-webgpu-adapter=swiftshader`) starts but its frames are not usable; without
`--disable-vulkan-surface` neither API starts. `mac` (Chrome for Testing headless on Apple M4 Max,
Metal) gives steady 60 Hz and correct screenshots, so Mac numbers are the ones that stand for "a
laptop".

**Size.** See the numbers in the web notes and the latest report; the top contributors come
from `twiggy top` on a names-preserving build (`PLAYSET_KEEP_NAMES=1 web/build.sh`).

### Packaging and numbers

Every number a README or release states comes from a measurement listed here, with the command
that reproduces it. 1 MB = 10^6 bytes and 1 GB = 10^9 bytes, as download pages count.

#### Playset, measured on 23 Dec 2026

- The release `playset` for x86_64 Linux (`cargo build --release -p playset` with the web
  runtime embedded; fat LTO, one codegen unit, stripped), built from the tree whose `check`
  treats click games as pointer games, is 18,245,968 bytes, 18.2 MB.
- The seven gallery games exported with the eedeca9 binary (`playset export gallery/<game>/game.js`)
  are single HTML files of 3,237,275 to 3,242,235 bytes, 3.2 MB each; the engine is 2.29 MB of
  that, packed.

#### Playtest speed, measured on 23 Dec 2026

The README's "times real time" is seconds of simulated play divided by wall-clock seconds, as
`playset playtest` prints it on its `ran` line: the 28 main runs (8 novice, 8 good, 8 expert,
3 idle, 1 explorer; 24 for races) to the win, the loss or 120 s, without the fix sweeps
(`--no-fix`), on 6 bot threads (`--threads 6`), on an Apple M4 Max, with the dev-profile binary the
gallery is made with (workspace crates at opt-level 1, dependencies at 3; the release binary is
not measured here). Two runs per game, both shown:

| game | bot | runs | play | wall | x real time |
|---|---|---|---|---|---|
| Palm Cove Grand Prix (kart, 6 karts) | racing line | 24 | 2,294 s | 14.7 s, 14.7 s | 156, 156 |
| Skeleton Siege (twin-stick, 5 waves) | twinstick | 28 | 1,650 s | 16.1 s, 14.8 s | 102, 111 |
| Canyon Ringrunner (flyer) | flyer | 28 | 1,326 s | 4.4 s, 4.3 s | 304, 308 |
| Asteroid Run (flyer, space) | flyer | 28 | 1,063 s | 2.5 s, 2.4 s | 427, 434 |
| Fox Sky Hop (platformer) | platformer | 28 | 490 s | 0.8 s, 0.8 s | 616, 629 |
| Sky Marble (marble) | marble | 28 | 978 s | 1.2 s, 1.2 s | 795, 799 |
| Bunny Bop (click game) | pointer | 28 | 1,033 s | 0.3 s, 0.3 s | 2,954, 3,154 |

The race and the shooter are the slowest: six karts drive the full physics for three laps with
every rival on the racing-line AI, and Skeleton Siege moves up to a dozen sword-swinging skeletons
that the script also pushes off walls and each other every step. A click game has no player body
and its pointer bot costs nothing. Speed depends on the game, not only the genre: the earlier
Skeleton Siege, a different run of the same prompt, played at 914 and 932 times real time on the
same machine. The
physics bench above measures the engine alone and gives higher numbers; these are what an agent
sees.

#### Playset against plain Claude Code, measured on 23 Dec 2026

The README's side-by-side (`docs/vs-plain-claude-code.png`) gives one prompt to the same model
twice, one run each:

- Prompts: "Use playset to make a kart racing game on a tropical island where I race five rivals
  over three laps, then export it as a web page." and "Make a kart racing game on a tropical
  island where I race five rivals over three laps, as one self-contained web page, index.html."
- Both are `claude -p` (Claude Code 2.1.357, `claude-opus-5-5`) in a new empty folder, with a
  minimal environment and `--setting-sources ""`: no settings, CLAUDE.md, memory or skills, only
  Claude Code's built-in plugins. The Playset run has only the Playset MCP server's tools
  (`--strict-mcp-config` with only that server, `--tools ""`); the plain run has Read, Write, Edit,
  Glob and Grep and no MCP server. Neither has a shell or a browser.
- Time is the session's wall clock and cost is the session's `total_cost_usd`, both from the
  final `result` line of `--output-format stream-json`.
- "Does it work" is one autopilot that plays both pages in headless Chrome: it holds the gas and
  steers along the trail of the leading rival, for up to 240 s, and logs console errors. A run
  counts as working if it finishes three laps with no error.

| | Playset | plain Claude Code |
|---|---|---|
| wall time | 288 s | 713 s |
| cost | $0.25 | $2.40 |
| agent turns, tool calls | 15, 14 | 9, 8 |
| output | `game.js`, 8 lines; one 3.24 MB HTML file | `index.html`, 1,186 lines, 60,064 bytes |
| tested by the agent | `check` twice, 4 playtests (72 bot races), a clip and a screenshot | not run; it says "I haven't run it in a browser" |
| autopilot | 3 laps, 6th of 6 in 2:24.7, no console errors | 3 laps, 6th of 6 in 1:50.6, no console errors |

The autopilot is weaker than the rivals in both games, so both finish last; it shows that each
race starts, counts three laps and ends, not which is harder. One run each is a sample, not a
distribution. A mini-golf prompt run the same way earlier that day gave 357 s and $1.41 for Playset
against 970 s and $2.92 for plain Claude Code, and the plain golf game was as playable.

#### Unity and Godot, measured on 22 Dec 2026

Reproduce with `python3 scripts/rival-sizes.py` (standard library only). `--stream` adds the
measured installed size of the Linux editor and Web Build Support. Unity's release API answers
403 to some datacenter addresses; then save its JSON from another machine and pass
`--unity-json FILE`.

Unity's current LTS is **Unity 6.7 LTS**. It shipped as 6000.7.0f1 on 9 Dec 2026
([announcement](https://unity.com/blog/unity-6.7-lts-is-now-available)). The latest patch,
6000.7.1f1 of 17 Dec 2026, is the release the API marks `recommended`. All Unity figures below are
6000.7.1f1.

| Unity 6000.7.1f1 | editor download | editor installed | Web Build Support download | Web Build Support installed |
|---|---|---|---|---|
| macOS arm64 (`.pkg`) | 5,097,890,896 B (5.10 GB) | 10.64 GB (API) | 2,169,958,471 B (2.17 GB) | 6.78 GB (API) |
| macOS x86_64 (`.pkg`) | 5,115,414,629 B (5.12 GB) | 10.53 GB (API) | 2,219,612,079 B (2.22 GB) | 6.87 GB (API) |
| Windows x86_64 (`.exe`) | 3,878,950,480 B (3.88 GB) | 9.20 GB (API) | 1,171,432,256 B (1.17 GB) | 6.30 GB (API) |
| Windows arm64 (`.exe`) | 3,822,836,384 B (3.82 GB) | 8.18 GB (API) | 1,171,432,256 B (1.17 GB) | 6.30 GB (API) |
| Linux x86_64 (`.tar.xz`) | 4,166,696,532 B (4.17 GB) | **9,260,386,738 B (9.26 GB), measured**; API says 9.36 GB | 1,658,309,136 B (1.66 GB) | **7,608,073,052 B (7.61 GB), measured**; API says 7.66 GB |

How each column was obtained:
- Downloads: the `downloadSize` of each file in Unity's public release API,
  `https://services.api.unity.com/unity/editor/release/v1/releases?stream=LTS&order=RELEASE_DATE_DESC`,
  then checked against the `Content-Length` of a HEAD request to the same `download.unity3d.com`
  URL. All ten files matched to the byte.
- Installed (API): the `installedSize` Unity publishes for the same file. Unity reports it but we
  could not check it, because the `.pkg` and `.exe` installers need macOS or Windows to unpack.
- Installed, measured (Linux): the editor archive was streamed with
  `curl | xz -dc | tar -tv`, adding up the sizes of the regular files without writing the archive
  or the files to disk. The editor is 61,913 files in 6,420 directories. Web Build Support is
  26,773 files. Each stream took 94 s and 74 s on a shared AMD EPYC 7B13 Linux machine. Inside
  the editor, `Editor/Data/Resources` is 4.99 GB, `Editor/Data/Tools` 1.53 GB, `MonoBleedingEdge`
  0.90 GB and `DotNetSdk` 0.63 GB, and the `Unity` executable is 123,765,416 B.

Making a browser game with Unity therefore takes the editor plus Web Build Support. On an
Apple Silicon Mac that is 7,267,849,367 B (7.27 GB) to download. On Linux it is 5.83 GB to
download and 16,868,459,790 B (16.87 GB) on disk, measured.

Unity Hub 4.0.4 (17 Dec 2026), from the Hub's update manifests
`https://public-cdn.cloud.unity3d.com/hub/prod/latest{,-mac,-linux}.yml` and HEAD requests:
- macOS arm64 `.dmg`: 40,353,810 B. macOS x86_64 `.dmg`: 46,068,416 B.
- Windows x64: `UnityHubSetup-x64.exe` at the stable CDN path is 193,133,232 B. The updater's
  `UnityHubSetup-4.0.4-x64-msix-converter.exe` is 62,501,328 B.
- Linux: the x86_64 AppImage is 63,339,000 B. The apt package `unityhub` 4.0.4 from
  `hub.unity3d.com/linux/repos/deb` is 49,471,360 B, with `Installed-Size` 158,076 KiB.

`unity.com/download` redirects anonymous clients to a sign-in page, so we could not tell which
Windows Hub file that page links to.

An empty Unity WebGL build: we did not build one, because the editor needs a signed-in licence.
The only careful public measurement we found is by Aras Pranckevičius, a former Unity engineer,
on Unity 6.0.23 (October 2024), Brotli compression
([gist](https://gist.github.com/aras-p/740c2d4f9977ce92b7de72b1394dd365)):
- default 3D (URP) template: 10.7 MB (3.7 MB data, 6.9 MB code);
- 2D template with the built-in pipeline: 7.7 MB;
- stripped by hand (no Input System, no Unity UI, highest stripping, "disk size with LTO"):
  2.0 MB.

It is an older Unity 6 patch than 6.7, so quote it with its version or not at all.

Unity editor cold start: there is no credible public measurement. Forum posts give 9 to 20 s on
unstated machines, and one review site gives 30 s with no method. We do not state a number.

| Godot 4.8-stable (10 Dec 2026) | download | unpacked |
|---|---|---|
| macOS arm64 editor zip | 66,346,009 B (66.3 MB) | 132,866,924 B |
| macOS x86_64 editor zip | 73,182,159 B (73.2 MB) | 155,162,860 B |
| Windows x86_64 editor zip | 70,001,334 B (70.0 MB) | 159,915,520 B |
| Linux x86_64 editor zip | 66,987,858 B (67.0 MB) | 138,918,352 B |
| export templates `.tpz` (every platform) | 1,351,038,273 B (1.35 GB) | 2,108,855,926 B |
| web template inside it, `godot.wasm` | | 32,012,415 B (9.5 MB gzip -9) |

Godot sizes are the GitHub release asset sizes. The unpacked size is the sum of the entries in
each zip's central directory, read with HTTP Range requests, so only a few kilobytes were
downloaded. An empty Godot web export ships that 32 MB `godot.wasm`, about 0.3 MB of JS and HTML,
and the project's `.pck`.

#### Continuous integration and releases

`.github/workflows/ci.yml` runs on every push and pull request:
- `test` on `ubuntu-latest` and `windows-latest`: build the release `playset`, run
  `cargo test --workspace --locked` in the dev profile, run `playset --version`, and write the binary
  size to the job summary. Linux installs the ALSA and udev headers and Mesa's software Vulkan
  driver (lavapipe), so renderer tests have a Vulkan adapter without a GPU.
- `macos` on `macos-latest` (Apple Silicon, Metal) does the same. It runs only when the repository
  is public, because private repositories pay ten times the minutes for macOS.
- `wasm` builds `playset-web` for `wasm32-unknown-unknown` with the `wasm` profile, then runs
  `web/build.sh` once that script exists, and reports the sizes.

`.github/workflows/release.yml` runs on tags `v*`. Asset names never change between versions, so
`https://github.com/apps-for-ai-agents/playset/releases/latest/download/<asset>` links stay valid:

| asset | built on | target |
|---|---|---|
| `playset-linux-x86_64.tar.gz` | `ubuntu-22.04` | `x86_64-unknown-linux-gnu` |
| `playset-windows-x86_64.zip` | `windows-latest` | `x86_64-pc-windows-msvc` |
| `playset-macos-arm64.tar.gz` | `macos-latest` | `aarch64-apple-darwin` |
| `playset-macos-x86_64.tar.gz` | `macos-latest`, cross | `x86_64-apple-darwin` |
| `playset-web.html` | `ubuntu-latest` | the single-file web runtime from `web/build.sh` |
| `SHA256SUMS.txt` | | checksums of the five files above |

Each archive holds a directory `playset-<platform>/` with the binary, `LICENSE`, and `README.md`,
`AGENTS.md` and `CHANGELOG.md` when present. The release notes are the `CHANGELOG.md` section
whose heading matches the tag (`## 0.1.0 - <date>` for `v0.1.0`), followed by the checksums.

Why these choices:
- **Linux is built on Ubuntu 22.04.** `ubuntu-latest` is Ubuntu 26.04 since late 2026. A binary
  linked there can need symbols that only newer glibc has. For example, C code such as QuickJS
  built against glibc 2.38 or later headers references `__isoc23_*` functions. Such a binary may
  not start on Debian 12 or Ubuntu 22.04. Building on 22.04 sets the floor at glibc 2.35. The target is `-gnu`, not `-musl`: wgpu, winit and cpal load
  `libvulkan`, `libX11`, `libwayland` and `libasound` at run time, and a static musl binary cannot
  load glibc libraries.
- **macOS:** `MACOSX_DEPLOYMENT_TARGET=11.0` is set for the Rust code and for the C code of
  QuickJS. The x86_64 build is cross-compiled on Apple Silicon and is not smoke-tested.
- **Pinned actions:** checkout v7.0.1, Swatinem/rust-cache v2.9.3, upload-artifact v7.0.2,
  download-artifact v8.0.2, softprops/action-gh-release v3.1.0, configure-pages v6.0.0,
  upload-pages-artifact v5.0.1, deploy-pages v5.0.1, taiki-e/install-action v2.91.6.

`.github/workflows/pages.yml` deploys the gallery on pushes to `main` when the repository is
public. It runs `web/build-site.sh _site`.

`.github/actions/web-tools` is shared by the three web jobs. It adds the wasm32 target and installs
`wasm-bindgen-cli` at the exact `wasm-bindgen` version in `Cargo.lock`, because the two must
match. It also installs `wasm-opt` from binaryen version_134.a, checked against its SHA-256, and
exports it as `WASM_OPT`.

The web runtime meets these workflows through two scripts:
- `web/build.sh` writes `web/dist/playset-web.html`, the single-file runtime.
- `web/build-site.sh <dir>` writes the gallery site into `<dir>`.

Both may use `wasm-bindgen` and `$WASM_OPT` from `PATH`.

`playset --version` is the smoke test for now. Once the CLI can check a game, the workflows
should also run `playset check` on an example game.

#### Binary size

`scripts/sizes.sh [--target T] [--bloat N] [--wasm]` builds the release `playset`, prints the
stripped size and the gzip -9 size, and with `--bloat N` lists the top crates by `.text` using
`cargo bloat` on an unstripped build. `TOOLCHAIN=1.100.0` selects a rustup toolchain, and
`COMMIT` labels a copy that has no `.git`.

Baseline on 22 Dec 2026, workspace skeleton (the CLI does not call the engine yet):

| target | `playset` stripped |
|---|---|
| x86_64-unknown-linux-gnu | 292,776 B (gzip -9 147,799 B) |
| aarch64-apple-darwin | 302,608 B (gzip -9 139,787 B) |
| x86_64-pc-windows-gnu (cross-built; `--version` runs under wine 9.0) | 260,608 B |

These are almost all `std`. To see what the finished engine will weigh, a probe binary linked
every heavy dependency at the workspace's versions and release profile, and used each one for
real:
- wgpu 31 created a device, compiled WGSL and submitted a frame;
- rquickjs 0.15 evaluated JS;
- rapier3d 0.36 stepped a world;
- cpal 0.18 opened an output stream;
- winit 0.30 created an event loop.

Linux x86_64 sizes, stripped:

| build | size |
|---|---|
| all five, opt-level 3 | 8,614,176 B |
| all five, opt-level "s" | 6,675,456 B |
| all five, opt-level "z" | 5,988,080 B |
| none (std, glam, serde_json) | 354,472 B |

What each dependency adds, measured by removing it from the full build:
- wgpu: 4,011,752 B
- rapier3d: 1,885,536 B
- rquickjs: 1,190,456 B
- winit: 1,021,072 B
- cpal: 75,616 B

The same full probe on macOS arm64 is 5,381,088 B. The renderer's `showcase` example, which is
wgpu with the real renderer and a PNG encoder, is 3,336,432 B on macOS arm64.

Ways to cut, as measured:
- **wgpu backends per platform: worth doing on Linux.** With `default-features = false` and
  `["std", "wgsl", "vulkan"]`, the GLES backend and its GLSL writer go, which saves 556,608 B on
  Linux (6.5% of the full probe). Machines without Vulkan would lose the renderer, so keep `gles`
  if those matter. On macOS it saves nothing: wgpu already builds only Metal there (16 B
  difference). On Windows, `dx12` alone drops Vulkan and GLES; that saving is not measured yet.
- **winit `wayland-csd-adwaita`:** dropping it saved nothing measurable in the combined build.
- **opt-level costs too much speed.** Measured on Apple Silicon with physics and JS only, as the
  median of 5 interleaved runs (400 balls, 600 steps, and a 3M-iteration JS loop):

  | opt-level | size | physics | JS loop |
  |---|---|---|---|
  | 3 | 2,726,016 B | 51,342 steps/s | 0.155 s |
  | "s" | 2,164,912 B | 35,842 steps/s (-30%) | 0.214 s |
  | "z" | 1,741,344 B | 16,154 steps/s (-69%) | 0.418 s |

  Keeping the hot crates (rapier3d, parry3d, nalgebra, simba, rquickjs) at 3 under a global "s"
  or "z" does not help with fat LTO: the full probe grew to 5,705,248 B and 5,573,232 B, against
  5,397,616 B at plain 3. Keep `opt-level = 3`. The rest of the release profile (fat LTO, one
  codegen unit, `panic = "abort"`, strip) is already the size-optimal set.
- **Biggest lever is not compiling unused code.** Keep cpal behind the `device` feature as it is,
  turn off the default features of crates nobody uses, and check `cargo tree -e features` when an
  area adds a dependency.

#### Windows

- Measured: the workspace cross-compiles for `x86_64-pc-windows-gnu` with mingw-w64 GCC 13, and
  the binary runs under wine 9.0.
- Not proven yet:
  - QuickJS (rquickjs-sys, C), cpal (WASAPI) and wgpu (DX12) with real use on Windows, which
    only CI on `windows-latest` with MSVC can prove fully;
  - whether wgpu finds the WARP software adapter for renderer tests on the runner.
