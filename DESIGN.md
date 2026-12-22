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
Off-road surface: top x0.5 plus drag. Boost pad: a 0.9 s boost. Walls: after the step, contacts
with a mostly horizontal normal reflect the pre-step velocity with 0.35 of the into-wall speed,
planar speed drops by up to 30% scaled by how head-on the hit is, and glancing hits turn the
heading along the wall, so karts never stick.

Measured with the defaults (`top_speed` 22, `accel` 18, `turn` 2.6): 95% of top speed in 1.53 s;
full steer at top speed 12.0 m radius with 10.6 degrees of slip; drift radius 8.3 m into the turn,
11.7 neutral, 16.4 counter-steered; levels after 0.38, 0.77 and 1.30 s of full drift; level-3
boost peaks at 29.3 m/s; braking 22 to 0 takes 7.9 m; off-road top 11 m/s. Walls at top speed: a
20-degree graze leaves 18.7 m/s and full speed 0.5 s later, 45 degrees leaves 13 m/s, head-on
bounces back at 5.4 m/s. On a bumpy heightfield for 900 steps the kart never goes below the ground
and its up vector stays above 0.6.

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
aliases `jump`, `double_jump`, `dash`, `torque`). Script tuning and agentx's sweeps use this.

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

Release build on the box, thread CPU time, best of three runs of 3600 steps (`cargo run --release
-p playset-physics --example bench`; the box is shared and busy, so wall-clock numbers swing up to
10x):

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
