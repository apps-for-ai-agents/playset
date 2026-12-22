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
  vehicles under 2,600, buildings under 4,500.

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
| Biped | body, head, leg_l, leg_r, arm_l, arm_r, cape, tail, wing_l, wing_r | idle breathing and look-around; walk and run blended by speed with stride phase from distance, body bob, lean and twist; jump tuck and fall flail from vertical_speed; `action` swings arm_r (attack) |
| Quadruped | body, head, neck, tail, leg_fl, leg_fr, leg_bl, leg_br | diagonal gait from distance, head bob, idle grazing, tail wag |
| Vehicle | body, wheel_fl, wheel_fr, wheel_bl, wheel_br, driver, turret, gun, prop | wheels spin by distance over wheel radius, front wheels steer with `turn` (±24°), body bob, squat on landing, pitch on acceleration, roll into turns, driver leans, turret yaws with turn, prop spins |
| Flyer | body, wing_l, wing_r, arm_l, arm_r, prop | wing flap, hover bob, tilt into motion |
| Spinner | spin (about Y), rotor (about Z), prop, orbit | steady spin with a gentle bob |
| Bobber | body | squash and stretch from vertical_speed and `action` |
| Swayer | crown, sway, cloth | wind sway |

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
  steer, leg_* parts walk, `spin` rotates, `lid` opens with action. With no `rig` given, the rig is
  guessed from the part names.
- Forgiving: an unknown shape becomes a box and adds a warning naming the nearest shapes and
  prefabs; a bad colour becomes grey with a warning; a JSON string is parsed; an empty spec yields
  a small magenta box. The model is one merged mesh per part with baked AO across all parts, so a
  40-part composite costs one draw per animated part, not 40 instances.

**Prefab list** (104 names, 75 aliases). `seed`, `color` and `size` apply to every prefab.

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

**nature** (19)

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
| `cactus` | saguaro cactus | seed, color |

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

**character** (11)

| name | what | params |
|---|---|---|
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

Aliases: model→composite, custom→composite, compound→composite, box→block, cube→block, bevel_box→rounded_block, wedge→ramp, ball_primitive→sphere, oak→tree, round_tree→tree, tree_round→tree, fir→pine, pine_tree→pine, spruce→pine, palm_tree→palm, birch_tree→birch, bare_tree→dead_tree, stone→rock, rock_round→rock, slab→rock_flat, spire→rock_tall, cliff_chunk→cliff, grass_tuft→grass, flower→flowers, toadstool→mushroom, box_crate→crate, treasure→chest, goal_flag→flag, arch→checkpoint, start→checkpoint, finish→checkpoint, signpost→sign, lamp_post→lamp, streetlight→lamp, spring_pad→spring, jump_pad→spring, bounce_pad→spring, spike→spikes, trap→spikes, switch→button, teleporter→portal, bullseye→target, cone_traffic→traffic_cone, tyre_stack→tyres, tires→tyres, tire_stack→tyres, cottage→house, townhouse→house_tall, player→hero, character→hero, enemy→slime, blob→slime, boss→golem, go_kart→kart, racer→kart, pickup_truck→truck, airplane→plane_vehicle, aeroplane→plane_vehicle, ship→spaceship, rocket→spaceship, ufo→spaceship, football→ball, soccer_ball→ball, pin→bowling_pin, hole→golf_hole, board→plank, crop→wheat, archer_tower→tower_arrow, cannon_tower→tower_cannon, mage_tower→tower_magic, minion→creep, dirt→soil, stall→market_stall, wall→castle_wall, keep→castle_tower.

**Previews and tests.** `cargo run -p playset-mesh --example sheet -- --out DIR [--mode
prefabs|seeds|poses] [--only names,categories] [--size 320] [--params JSON]` renders each prefab
with the real renderer offscreen and writes PNGs plus `stats.tsv` (triangles, parts, dimensions,
build time, rig). `tests/mesh.rs` checks every prefab for three seeds: finite data, unit normals,
faces agreeing with their normals, AO range, triangle budget, ground contact, determinism, the
size and colour params, name resolution, rig poses and composite parsing.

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
