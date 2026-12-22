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
(owner writes)

### Web runtime and export
(owner writes)

### Packaging and numbers
(owner writes)
