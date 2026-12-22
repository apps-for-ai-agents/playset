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
(owner writes)

### Packaging and numbers

Every number a README or release states comes from a measurement listed here, with the command
that reproduces it. 1 MB = 10^6 bytes and 1 GB = 10^9 bytes, as download pages count.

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
`https://github.com/mikamika06/playset/releases/latest/download/<asset>` links stay valid:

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
