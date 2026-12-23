# How Claude Code made Asteroid Run

Model `claude-opus-5-5`, 1.4 minutes, 1 message(s) from the person, 21 agent turns, 20 tool calls. Claude Code (claude -p) in a new empty folder with no settings, CLAUDE.md, memory or skills; its only tools were the playset MCP server's.

Images the agent looked at are left out here; the raw session is in `transcript.jsonl.gz`.

---

**Person:** Use playset to make a game where I fly a little spaceship through an asteroid field to reach a space station, then export it as a web page.

`playset.guide` {}

<details><summary>result</summary>

```text
# Making games with Playset

A Playset game is one JavaScript file, `game.js`. Top-level code runs once and builds the scene;
callbacks do the rest. Everything is on the global `g`. Units are metres and seconds, Y is up,
angles are degrees, models face +Z.

'''js
g.title("Coin Dash", { goal: "Collect every coin, then reach the flag" })
g.world({ sky: "day", ground: "grass" })
const hero = g.spawn("hero", { at: [0, 0, 0], control: "platformer", tag: "player" })
for (let i = 0; i < 8; i++) g.spawn("coin", { at: [0, 1, 4 + i * 2], tag: "pickup" })
g.spawn("flag", { at: [0, 0, 22], tag: "goal" })
g.scatter(["tree", "pine", "rock", "flowers"], { count: 80 })
g.music("upbeat")
'''

That is a complete game: the camera follows the player, coins are collected with a sound and
sparkles, the score shows, touching the flag wins, falling off costs a life, and there is a title
card and an end card with restart. Add callbacks only for what is different about your game.

'''sh
playset run game.js          # window, hot reload on save, F12 screenshot, F5 reload
playset check game.js        # load and step headless, print errors and warnings
playset playtest game.js     # bots play it and report
playset shot game.js         # render a screenshot without a window
'''

Through MCP (`playset mcp`) the same loop is `new_game`, `check`, `playtest`, `screenshot`, `clip`
and `export_web`. A client without its own file tools can use `read_file`, `write_file` and
`edit_file`, which work inside the folder the server runs in.

## Rules of thumb

- Tag things by role. The tags `player`, `pickup` (or `coin`), `goal`, `checkpoint`, `hazard`,
  `enemy` come with working behaviour and are what the playtester looks for.
- Pass plain options objects. Unknown option names are errors with a suggestion
  (`unknown option 'colr'. Did you mean 'color'?`), so a typo never fails silently.
- Vectors can be `[x, y, z]`, `[x, z]` (y = 0), `{x, y, z}`, a single number, or an entity.
- Colours can be names (`"crimson"`, any CSS name such as `"dodgerblue"`), `"#ff8800"`,
  `0xff8800` or `[r, g, b]` in 0..1 or 0..255.
- `rot` is a yaw in degrees (`rot: 90` faces +X), or `[pitch, yaw, roll]`.
- Randomness: `Math.random`, `g.rand` and everything else are seeded, so a run repeats exactly.
- `g.names(list)` returns valid names: `"prefabs"`, `"sfx"`, `"music"`, `"fx"`, `"sky"`,
  `"colors"`, `"ease"`, `"control"`, `"ai"`, `"camera"`, `"spawn"`, `"world"`, `"scatter"`,
  `"props"`, `"ops"`.
- Errors point at yo
... (23267 more characters)
```

</details>

`playset.new_game` {"path": "games/asteroid_run.js", "genre": "flyer"}

<details><summary>result</summary>

```text
wrote games/asteroid_run.js (flyer starter, 17 lines). Next: check, then playtest, then screenshot.

g.title("Ring Run", { goal: "Fly through the golden rings to the finish" })
g.world({ terrain: "island" })
const plane = g.spawn("plane_vehicle", { at: [0, 20, -45], control: "flyer", tag: "player" })
const path = i => [Math.sin(i * 0.55) * 18, 20 + Math.sin(i * 0.9) * 5, i * 40]
for (let i = 0; i < 9; i++) g.spawn("torus", { at: path(i), params: { size: [8, 0.6, 8], thickness: 0.3 }, rot: [90, 0, 0], color: "gold", glow: 0.6, tag: ["ring", "trigger"] })
g.spawn("torus", { at: path(9), params: { size: [11, 0.8, 11], thickness: 0.45 }, rot: [90, 0, 0], color: "lime", glow: 0.6, tag: "goal" })
const passed = new Set()
g.onTouch("player", "ring", (p, ring) => {
  if (passed.has(ring.id)) return
  passed.add(ring.id)
  g.score += 1
  ring.color = "mint"
  ring.emissive = 0.3
  g.sfx("gem", { pitch: 1 + passed.size * 0.08 })
  g.fx("sparkle", ring.pos)
})
g.countdown(50, () => g.lose("Out of time"))
```

</details>

`playset.api_search` {"query": "space"}

<details><summary>result</summary>

```text
kit space:
spaceship (vehicle): spaceship with glowing engines; params color. g.spawn("spaceship", { at: [0, 0, 0], size: 4.3 })  // as built 4.3 x 1.5 x 4.0 m (w h d), it floats 0.1 m above at
asteroid (space): lumpy cratered space rock, pivot at the centre; params seed, color, radius. g.spawn("asteroid", { at: [0, 0, 0], size: 2.7 })  // as built 2.7 x 1.9 x 2.1 m (w h d)
planet (space): planet, pivot at the centre: 0 ringed gas giant with a storm spot, 1 ringed ice giant, 2 earthlike with clouds and ice caps, 3 lava world; params seed, variant 0-3, color, radius, ring. g.spawn("planet", { at: [0, 0, 0], size: 14.1 })  // as built 13.4 x 6.0 x 14.1 m (w h d)
satellite (space): gold-foil satellite with solar wings and a dish, slow spin (Spinner, part spin); params color (foil). g.spawn("satellite", { at: [0, 0, 0], size: 4.5 })  // as built 4.5 x 1.7 x 0.8 m (w h d), at is the centre
space_station (space): space station with a spinning habitat ring, solar arrays and a docking port (Spinner, ring is part spin); params color (accent). g.spawn("space_station", { at: [0, 0, 0], size: 5.5 })  // as built 5.5 x 4.3 x 5.5 m (w h d), at is the centre
robot (character): friendly robot (Biped); params color. g.spawn("robot", { at: [0, 0, 0], size: 1.6 })  // as built 0.8 x 1.6 x 0.5 m (w h d), at is the base
portal (prop): glowing portal ring; params color. g.spawn("portal", { at: [0, 0, 0], size: 3.7 })  // as built 3.7 x 3.0 x 0.9 m (w h d), at is the base
gem (pickup): faceted gem; params color. g.spawn("gem", { at: [0, 0, 0], size: 0.6 })  // as built 0.6 x 0.5 x 0.6 m (w h d), it floats 0.1 m above at
sky space: black sky full of stars, no fog, bright sun: for space games. g.world({ sky: "space" })
music epic: heroic minor-key loop, 100 bpm: adventures, battles, space. g.music("epic")
music tense: dark suspense loop, 96 bpm: stealth, timers, danger. g.music("tense")
music boss: fast aggressive loop, 168 bpm: boss fights and final waves. g.music("boss")
sfx laser: sci-fi laser zap. g.sfx("laser")
sfx shoot: gunshot or blaster shot. g.sfx("shoot")
sfx explosion: big boom. g.sfx("explosion")
sfx small_explosion: small pop-boom for little blasts. g.sfx("small_explosion")
sfx boost: engine boost surge. g.sfx("boost")
sfx alarm: warning alarm. g.sfx("alarm")
sfx powerup: rising power-up sweep. g.sfx("powerup")
fx explosion: fireball burst with smoke and flying debris. g.fx("explosion", pos)
fx debris: chunks and shards flying apart. g.fx("debris", pos)
fx spark: met
... (1492 more characters)
```

</details>

`playset.write_file` {"path": "games/asteroid_run.js", "content": "g.title(\"Asteroid Run\", {\n  goal: \"Fly through the asteroid field and dock at the space station\",\n})\ng.world({ sky: \"space\", ground: false, gravity: 0, killY: -200, bloom: 0.6 })\n\nconst FIELD = g.tune(\"field_length\", 260, { min: 160, max: 400 })\nconst DENSITY = g.tune(\"asteroids\", 90, { min: 30, max: 180 })\nconst LANE = g.tune(\"lane_w
... (2150 more characters)

<details><summary>result</summary>

```text
wrote games/asteroid_run.js (59 lines). Next: check.
```

</details>

`playset.check` {"path": "games/asteroid_run.js"}

<details><summary>result</summary>

```text
asteroid_run.js: ok (3 warnings); next: playtest for win rates and difficulty
  ran      3 runs (flyer bot) in 1.2 s, 18 s of play
  goal     Fly through the asteroid field and dock at the space station
  player   speed 16.0 m/s
  warning  camera_sky: holding S (back toward the camera) from the start leaves only sky in view for 1.3 s from 0.0 s: player at (0.0, 20.9, -39.9), camera at (0.0, 23.0, -49.8)
           fix: lose or respawn as soon as the player drops below the level, or keep the camera above the player looking down at the ground
  warning  goal_overshoot: flying on past the goal (boost held, passing 11 m to its side), the player is 117 m beyond it at 24.9 s and the game is still running: nothing ends the run, turns the player back or shows the way back
           fix: when the player passes the goal, end the run (g.lose("You missed the station")) or turn them back with a visible guide, or make the goal a gate wider than the route so passing it counts
  warning  mostly_sky: only 12 % of the frame at 1.0 s shows anything but sky
           why: camera at (0.2, 23.5, -34.3) looking at (1.2, 21.6, -17.0)
           fix: follow the player with g.camera.follow(player, { distance: 8, height: 4 }) or point the camera at the level

[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-space-run/4673d2d6-3d65-439d-825c-165341dd2347/tool-results/mcp-playset-blob-1798043927963-ajpkql.png]
```

</details>

`playset.edit_file` {"path": "games/asteroid_run.js", "old_text": "g.light(end, { color: \"lightcyan\", intensity: 4, range: 60 })", "new_text": "g.light(end, { color: \"lightcyan\", intensity: 4, range: 60 })\n// The whole docking approach counts: a wide invisible zone in front of the station.\ng.spawn(\"block\", { at: [end[0], end[1] - 20, end[2] - 14], size: [44, 40, 6], visible: false, tag: \"goal\" })\ng.onUpdat
... (109 more characters)

<details><summary>result</summary>

```text
edited games/asteroid_run.js: replaced 1 occurrence (first at line 46). Next: check.
```

</details>

`playset.playtest` {"path": "games/asteroid_run.js"}

<details><summary>result</summary>

```text
asteroid_run.js: beatable: novice 8/8, good 8/8, expert 8/8; fastest win 19.1 s (0 errors, 2 warnings)
  ran      28 runs (flyer bot) in 6.2 s, 639 s of play, 102x real time
  goal     Fly through the asteroid field and dock at the space station
  player   speed 16.0 m/s
  wins     novice 8/8 (20 s), good 8/8 (19 s), expert 8/8 (19 s)
  warning  too_easy: every run won, novice included (8/8, median 20 s), and no run took damage or lost: nothing threatens the player
           fix: add a hazard, an enemy, a timer or a harder jump on the way to the goal; sweep a g.tune value to find where novice drops to ~70 %
  warning  camera_sky: the camera shows only sky in 24 of 28 runs: 19.7 s from 0.0 s (novice flyer, seed 5), player at (0.0, 20.9, -39.9), camera at (0.0, 23.0, -49.7)
           fix: aim the camera at the ground the player stands on: a higher follow looking down (g.camera.follow(player, { distance, height })), or put scenery or a floor in view
  sweep    tune field_length (novice/expert wins): 160 -> 100/100 %, 220 -> 100/100 %, 260 -> 100/100 %, 280 -> 100/100 %, 340 -> 100/100 %, 400 -> 100/100 %
  sweep    tune asteroids (novice/expert wins): 30 -> 100/100 %, 67.5 -> 100/100 %, 90 -> 100/100 %, 105 -> 100/100 %, 142.5 -> 100/100 %, 180 -> 100/100 %
  sweep    tune lane_width (novice/expert wins): 5 -> 100/100 %, 7.75 -> 100/100 %, 9 -> 100/100 %, 10.5 -> 100/100 %, 13.2 -> 100/100 %, 16 -> 100/100 %
```

</details>

`playset.edit_file` {"path": "games/asteroid_run.js", "old_text": "// Big background rocks", "new_text": "// Drifting asteroids that sweep back and forth across the safe lane.\nconst DRIFT = g.tune(\"drift_speed\", 9, { min: 3, max: 18 })\nconst DRIFTERS = g.tune(\"drifters\", 14, { min: 4, max: 30 })\nfor (let i = 0; i < DRIFTERS; i++) {\n  const z = 20 + (i + 0.5) * (FIELD - 40) / DRIFTERS\n  const c = lane(z), ver
... (475 more characters)

<details><summary>result</summary>

```text
edited games/asteroid_run.js: replaced 1 occurrence (first at line 29). Next: check.
```

</details>

`playset.playtest` {"path": "games/asteroid_run.js"}

<details><summary>result</summary>

```text
asteroid_run.js: beatable: novice 8/8, good 8/8, expert 8/8; fastest win 19.4 s (0 errors, 2 warnings)
  ran      28 runs (flyer bot) in 7.5 s, 667 s of play, 89x real time
  goal     Fly through the asteroid field and dock at the space station
  player   speed 16.0 m/s
  wins     novice 8/8 (21 s), good 8/8 (21 s), expert 8/8 (20 s)
  warning  too_easy: every run won, novice included (8/8, median 21 s), and no run took damage or lost: nothing threatens the player
           fix: add a hazard, an enemy, a timer or a harder jump on the way to the goal; sweep a g.tune value to find where novice drops to ~70 %
  warning  camera_sky: the camera shows only sky in 14 of 28 runs: 4.5 s from 0.0 s (expert flyer, seed 8), player at (0.0, 20.9, -39.9), camera at (0.0, 23.0, -49.7)
           fix: aim the camera at the ground the player stands on: a higher follow looking down (g.camera.follow(player, { distance, height })), or put scenery or a floor in view
  sweep    tune field_length (novice/expert wins): 160 -> 100/100 %, 220 -> 100/100 %, 260 -> 100/100 %, 280 -> 100/100 %, 340 -> 100/100 %, 400 -> 100/100 %
  sweep    tune asteroids (novice/expert wins): 30 -> 100/100 %, 67.5 -> 100/100 %, 90 -> 100/100 %, 105 -> 100/100 %, 142.5 -> 100/100 %, 180 -> 100/100 %
  sweep    tune lane_width (novice/expert wins): 5 -> 100/100 %, 7.75 -> 100/100 %, 9 -> 100/100 %, 10.5 -> 100/100 %, 13.2 -> 100/100 %, 16 -> 100/100 %
```

</details>

`playset.clip` {"path": "games/asteroid_run.js", "seconds": 10, "start": 3}

<details><summary>result</summary>

```text
files: games/.playset/asteroid_run-clip.gif, games/.playset/asteroid_run-clip-sheet.png
games/.playset/asteroid_run-clip.gif 10.0 s from 3.0 s, 640x360 at 15 fps, 2525 KB; kept under 3 MB: every second frame kept (7.5 fps); bot flyer; on average 12 % of pixels change per frame, 0 of 149 frames identical to the previous one; game playing score 9
camera problem: the camera shows only sky for 1.0 s from 3.0 s, player at (3.2, 21.9, 7.6)
camera problem: the camera shows only sky for 0.3 s from 4.3 s, player at (6.5, 24.3, 27.4)
camera problem: the camera shows only sky for 2.1 s from 6.3 s, player at (12.1, 24.8, 58.6)
camera problem: the camera shows only sky for 1.2 s from 9.1 s, player at (13.6, 21.0, 103.6)
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-space-run/4673d2d6-3d65-439d-825c-165341dd2347/tool-results/mcp-playset-blob-1798043958756-bg785j.png]
```

</details>

**Claude:** The game runs and looks good, but the bots fly through without getting hit, so it's too easy. I'm making the drifting asteroids actually cross the flight path.

`playset.edit_file` {"path": "games/asteroid_run.js", "old_text": "  const start = i % 2 ? b : a\n  g.spawn(\"asteroid\", {\n    at: start, size: g.rand(4, 6.5), seed: 300 + i, color: \"sienna\", spin: 60, tag: \"hazard\",\n    ai: { type: \"patrol\", points: [start, start === a ? b : a], speed: DRIFT * g.rand(0.8, 1.2), wait: 0 },\n  })\n}", "new_text": "  const rock = g.spawn(\"asteroid\", {\n    at: c, size: g.ran
... (435 more characters)

<details><summary>result</summary>

```text
edited games/asteroid_run.js: replaced 1 occurrence (first at line 37). Next: check.
```

</details>

`playset.edit_file` {"path": "games/asteroid_run.js", "old_text": "  const b = vertical ? [c[0], c[1] + w * 0.6, z] : [c[0] + w, c[1], z]\n", "new_text": ""}

<details><summary>result</summary>

```text
edited games/asteroid_run.js: replaced 1 occurrence (first at line 36). Next: check.
```

</details>

`playset.edit_file` {"path": "games/asteroid_run.js", "old_text": "  const a = vertical ? [c[0], c[1] - w * 0.6, z] : [c[0] - w, c[1], z]\n", "new_text": ""}

<details><summary>result</summary>

```text
edited games/asteroid_run.js: replaced 1 occurrence (first at line 35). Next: check.
```

</details>

`playset.edit_file` {"path": "games/asteroid_run.js", "old_text": "for (let i = 0; i < DRIFTERS; i++) {", "new_text": "const drifters = []\nfor (let i = 0; i < DRIFTERS; i++) {"}

<details><summary>result</summary>

```text
edited games/asteroid_run.js: replaced 1 occurrence (first at line 32). Next: check.
```

</details>

`playset.playtest` {"path": "games/asteroid_run.js"}

<details><summary>result</summary>

```text
asteroid_run.js: beatable: novice 8/8, good 8/8, expert 8/8; fastest win 19.3 s (0 errors, 2 warnings)
  ran      28 runs (flyer bot) in 8.2 s, 663 s of play, 81x real time
  goal     Fly through the asteroid field and dock at the space station
  player   speed 16.0 m/s
  wins     novice 8/8 (21 s), good 8/8 (20 s), expert 8/8 (20 s)
  warning  too_easy: every run won, novice included (8/8, median 21 s), and no run took damage or lost: nothing threatens the player
           fix: add a hazard, an enemy, a timer or a harder jump on the way to the goal; sweep a g.tune value to find where novice drops to ~70 %
  warning  camera_sky: the camera shows only sky in 18 of 28 runs: 4.7 s from 0.0 s (novice flyer, seed 8), player at (0.0, 20.9, -39.9), camera at (0.0, 23.0, -49.7)
           fix: aim the camera at the ground the player stands on: a higher follow looking down (g.camera.follow(player, { distance, height })), or put scenery or a floor in view
  sweep    tune field_length (novice/expert wins): 160 -> 100/100 %, 220 -> 100/100 %, 260 -> 100/100 %, 280 -> 100/100 %, 340 -> 100/100 %, 400 -> 100/100 %
  sweep    tune asteroids (novice/expert wins): 30 -> 100/100 %, 67.5 -> 100/100 %, 90 -> 100/100 %, 105 -> 100/100 %, 142.5 -> 100/100 %, 180 -> 100/100 %
  sweep    tune lane_width (novice/expert wins): 5 -> 100/100 %, 7.75 -> 100/100 %, 9 -> 100/100 %, 10.5 -> 100/100 %, 13.2 -> 100/100 %, 16 -> 100/100 %
```

</details>

`playset.run_steps` {"path": "games/asteroid_run.js", "inputs": ".600 J600"}

<details><summary>result</summary>

```text
1200 frames (20.00 s) of asteroid_run.js
state won score 0 health 3 lives 3

player every 0.5 s:
  0.50 s  player (0.00, 20.00, -32.00)  speed 16.0 m/s  vy 0.0
  1.00 s  player (0.00, 20.00, -24.00)  speed 16.0 m/s  vy 0.0
  1.50 s  player (0.00, 20.00, -16.00)  speed 16.0 m/s  vy 0.0
  2.00 s  player (0.00, 20.00, -8.00)  speed 16.0 m/s  vy 0.0
  2.50 s  player (0.00, 20.00, 0.00)  speed 16.0 m/s  vy 0.0
  3.00 s  player (0.00, 20.00, 8.00)  speed 16.0 m/s  vy 0.0
  3.50 s  player (0.00, 20.00, 16.00)  speed 16.0 m/s  vy 0.0
  4.00 s  player (0.00, 20.00, 24.00)  speed 16.0 m/s  vy 0.0
  4.50 s  player (0.00, 20.00, 32.00)  speed 16.0 m/s  vy 0.0
  5.00 s  player (0.00, 20.00, 40.00)  speed 16.0 m/s  vy 0.0
  5.50 s  player (0.00, 20.00, 48.00)  speed 16.0 m/s  vy 0.0
  6.00 s  player (0.00, 20.00, 56.00)  speed 16.0 m/s  vy 0.0
  6.50 s  player (0.00, 20.00, 64.00)  speed 16.0 m/s  vy 0.0
  7.00 s  player (0.00, 20.00, 72.00)  speed 16.0 m/s  vy 0.0
  7.50 s  player (0.00, 20.00, 80.00)  speed 16.0 m/s  vy 0.0
  8.00 s  player (0.00, 20.00, 88.00)  speed 16.0 m/s  vy 0.0
  8.50 s  player (0.00, 20.00, 96.00)  speed 16.0 m/s  vy 0.0
  9.00 s  player (0.00, 20.00, 104.00)  speed 16.0 m/s  vy 0.0
  9.50 s  player (0.00, 20.00, 112.00)  speed 16.0 m/s  vy 0.0
 10.00 s  player (0.00, 20.00, 120.00)  speed 16.0 m/s  vy 0.0
 10.50 s  player (0.00, 20.00, 130.58)  speed 26.0 m/s  vy 0.0
 11.00 s  player (0.00, 20.00, 144.81)  speed 28.8 m/s  vy 0.0
 11.50 s  player (0.00, 20.00, 159.21)  speed 28.8 m/s  vy 0.0
 12.00 s  player (0.00, 20.00, 172.40)  speed 24.0 m/s  vy 0.0
 12.50 s  player (0.00, 20.00, 183.09)  speed 19.0 m/s  vy 0.0
 13.00 s  player (0.00, 20.00, 191.51)  speed 16.0 m/s  vy 0.0
 13.50 s  player (0.00, 20.00, 199.51)  speed 16.0 m/s  vy 0.0
 14.00 s  player (0.00, 20.00, 207.51)  speed 16.0 m/s  vy 0.0
 14.50 s  player (0.00, 20.00, 215.51)  speed 16.0 m/s  vy 0.0
 15.00 s  player (0.00, 20.00, 223.51)  speed 16.0 m/s  vy 0.0
 15.50 s  player (0.00, 20.00, 231.51)  speed 16.0 m/s  vy 0.0
 16.00 s  player (0.00, 20.00, 239.51)  speed 16.0 m/s  vy 0.0
 16.50 s  player (0.00, 20.00, 247.51)  speed 16.0 m/s  vy 0.0
 17.00 s  player (0.00, 20.00, 255.51)  speed 16.0 m/s  vy 0.0
 17.37 s  player (0.00, 20.00, 261.91)  speed 16.0 m/s  vy 0.0
 17.37 s  player (0.00, 20.00, 263.91)  speed 16.0 m/s  vy 0.0
 17.37 s  player (0.00, 20.00, 266.57)  speed 16.0 m/s  vy 0.0
 17.37 s  player (0.00, 20.00, 266.57)  speed 16.0 m/s  vy 0.0
 17.37 s  player (0.00, 2
... (1437 more characters)
```

</details>

**Claude:** Touches register but my custom handler replaced the built-in damage rule. Adding damage explicitly.

`playset.edit_file` {"path": "games/asteroid_run.js", "old_text": "g.onTouch(\"player\", \"hazard\", (p, rock) => {\n  g.shake(0.5)", "new_text": "let lastHit = -9\ng.onTouch(\"player\", \"hazard\", (p, rock) => {\n  if (g.time - lastHit < 1.2) return\n  lastHit = g.time\n  p.damage(1, rock)\n  p.flash(\"red\", 0.2)\n  g.shake(0.5)"}

<details><summary>result</summary>

```text
edited games/asteroid_run.js: replaced 1 occurrence (first at line 71). Next: check.
```

</details>

`playset.playtest` {"path": "games/asteroid_run.js"}

<details><summary>result</summary>

```text
asteroid_run.js: beatable: novice 6/8, good 8/8, expert 8/8; fastest win 19.9 s (0 errors, 1 warning)
  ran      28 runs (flyer bot) in 1.4 s, 1034 s of play, 713x real time
  goal     Fly through the asteroid field and dock at the space station
  player   speed 16.0 m/s
  wins     novice 6/8 (35 s), good 8/8 (34 s), expert 8/8 (35 s)
  warning  camera_sky: the camera shows only sky in 18 of 28 runs: 6.7 s from 11.7 s (expert flyer, seed 3), player at (7.9, 16.4, 140.9), camera at (11.5, 21.7, 116.2)
           fix: aim the camera at the ground the player stands on: a higher follow looking down (g.camera.follow(player, { distance, height })), or put scenery or a floor in view
```

</details>

**Claude:** Novice 6/8 is a good difficulty. Taking a final look and exporting.

`playset.screenshot` {"path": "games/asteroid_run.js", "at": 16}

`playset.export_web` {"path": "games/asteroid_run.js", "out": "dist/asteroid_run.html", "title": "Asteroid Run"}

<details><summary>result</summary>

```text
saved games/.playset/asteroid_run-shot.png
asteroid_run.js at 16.0 s, 1280x720, bot flyer, view game: mean brightness 0.07, dark 77 %, blown 0 %; game playing score 9; game camera: spaceship 157 px tall (1/5 of the view)
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-space-run/4673d2d6-3d65-439d-825c-165341dd2347/tool-results/mcp-playset-blob-1798043987005-npurjp.png]
```

</details>

<details><summary>result</summary>

```text
wrote dist/asteroid_run.html (3.24 MB, engine 2.29 MB packed); open it in a browser or put it on any static host
```

</details>

**Claude:** I made **Asteroid Run** and exported it as a web page.

- **Game source:** `games/asteroid_run.js`
- **Web page:** `dist/asteroid_run.html` is one self-contained file. Open it in a browser or put it on any static host.

**How it plays**
- You fly a small spaceship through a winding asteroid field toward a space station with a spinning ring.
- Glowing cyan fuel cells mark a safe path through the field and add to your score.
- Asteroids hurt on contact, and you have 3 health. Every few dozen metres a brown asteroid swings back and forth or up and down across the safe path, so you have to time your way past.
- You win by flying into the docking zone in front of the station. You lose if your oxygen runs out after 70 seconds, or if you fly past the station.
- The scenery includes background asteroids, a ringed gas giant and a lava planet.
- **Controls:** W/S climb and dive, A/D steer, Space boost, Shift slow down.

**Testing:** At first the game was too easy because no bot ever took damage. My own collision code had replaced the built-in damage rule, so I added the damage back. In the last automated playtest, novice bots won 6 of 8 runs and the better bots won 8 of 8, taking about 35 seconds. The check reports no errors.

One warning is still there: the camera often shows "only sky". That's expected for a game set in open space, where the background is empty starfield, and the screenshots look fine.

If you want to change the difficulty, the values at the top of the file control the number of asteroids, how wide the safe path is, how fast the drifting asteroids move and how long the field is.

