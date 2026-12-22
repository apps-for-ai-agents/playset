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
6. Bloom: 6-level mip chain, 13-tap downsample with Karis average and a soft threshold on the
   first level, tent upsample added back up the chain.
7. Post: exposure, tone mapping, grading (saturation, contrast as an S-curve, warmth), vignette,
   fade colour, sRGB encode when the target is not an sRGB format, blue-noise dither.
8. HUD on top of the final image (see below).

Shading (`mesh.wgsl`). Stylized PBR: wrapped Lambert so shadow terminators stay soft, GGX
specular from `Vertex.mat` (roughness, metallic), optional toon ramp (`env.toon`). Ambient is a
hemisphere from the sky colours with a cool tint: the up-facing part leans to the zenith colour,
so shadows read cool against a warm sun, as in A Short Hike or Tiny Glade at sunset. A small sky
reflection and a rim term keep dark sides readable. Emissive is `Vertex.mat[2]` (windows, lamps)
plus `Instance.emissive` (hit flashes); both feed bloom. Point lights fall off as
`intensity / (d^2 + 1)` times a smooth window to `range`, so intensity is roughly brightness at
1 m. Every lit surface gets world-space macro variation (low-frequency value and hue noise over
tens of metres) plus fine grain, so a large flat plane never reads as one flat colour or shows a
repeating tile; `Instance.flags` bit 64 turns it off (UI-like props, exact colours). `flags::WIND`
sways vertices by height; `flags::UNLIT` skips lighting.

Sky and fog (`sky.wgsl`, `common.wgsl`). The sky is analytic: a three-band gradient (horizon,
middle, zenith) whose horizon colour depends on the direction to the sun (warm on the sun side,
cooler opposite, strongly so when the sun is low), a warm band near the sun at sunset, sun disc
and halo, two layers of fbm clouds (`env.clouds`), stars and a moon at night (`env.stars`).
Below the horizon the sky draws a lit ground plane fading into fog, and the same fog function
shades geometry: exponential height fog with analytic integration plus a fade to the horizon
colour near the camera's far plane, so distant ground melts into the sky instead of ending in a
line. Fog colour also follows the sun direction.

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
portal. Continuous presets run as emitters (`start`, `move_emitter`, `stop`).

Tone mapping. Default is Khronos PBR Neutral: in a side-by-side on the showcase scenes it kept
the authored palette (saturated toy colours) where AgX washed them out and ACES shifted hues.
AgX and ACES stay available in `RenderOptions::tonemap`.

HUD (`hud.rs`, `hud.wgsl`). Text is one signed-distance-field atlas of Fredoka (SIL Open Font
License 1.1, `assets/fonts/OFL.txt`; variable font baked at weight 600) with Latin-1, common
punctuation, GPOS kerning pairs and drawn symbols (stars, hearts, arrows, checks, crosses,
shapes) that the font lacks. The atlas (1024x356, RLE-packed, about 270 KB) is generated by
`cargo run -p playset-render --example font_atlas` and embedded. Text with `shadow: true` gets a
dark outline and a soft drop shadow; rects are rounded with analytic anti-aliasing; bars have a
back plate, an inset glossy fill and a soft shadow. `HudItem` sizes and offsets are pixels at a
1080-pixel-high reference and scale with the window. `WorldText` and `WorldBar` are projected
from world positions, shrink a little with distance, fade out beyond 60 m and are drawn far to
near. All HUD items are one vertex buffer and one draw call. `Renderer::measure_text` gives the
size of a string for layout.

Costs (RTX 3070, Vulkan, 1920x1080, MSAA 4x, all effects on, GPU timestamps averaged over 60
frames, showcase scenes of 60-300 instances, before the HUD pass existed):

| scene | total | main | shadows | prepass | SSAO | bloom | post |
|---|---|---|---|---|---|---|---|
| island (sunset, water) | 1.15 ms | 0.78 | 0.04 | 0.03 | 0.15 | 0.10 | 0.06 |
| track (day, 300 instances) | 0.80 ms | 0.37 | 0.13 | 0.03 | 0.14 | 0.09 | 0.05 |
| night (16 point lights) | 1.58 ms | 1.08 | 0.14 | 0.05 | 0.16 | 0.09 | 0.06 |
| fx (296 particles) | 0.79 ms | 0.45 | 0.04 | 0.02 | 0.15 | 0.09 | 0.05 |

The GPU is shared with other jobs, so single runs vary by up to 4x; these are quiet-machine
averages. The 2,000-instance plus 2,000-particle benchmark (`showcase bench`) and WebGL2 timings
on a laptop are still to be measured.

Conventions: meshes are counter-clockwise front faces (the outline pass culls front faces of the
hull); vertex and environment colours are linear; mesh ids `u32::MAX-3..=u32::MAX` are reserved
for built-in meshes (particle cube and shard, water grid).

### Audio
(owner writes)

### Agent experience: playtest, MCP, shots and clips
(owner writes)

### Web runtime and export
(owner writes)

### Packaging and numbers
(owner writes)
