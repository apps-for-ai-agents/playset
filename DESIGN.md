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
(owner writes)

### Web runtime and export
(owner writes)

### Packaging and numbers
(owner writes)
