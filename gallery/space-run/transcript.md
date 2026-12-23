# How Claude Code made Space Run

Model `claude-opus-5-5`, 2.2 minutes, 1 message(s) from the person, 37 agent turns, 36 tool calls. Claude Code (claude -p) in an empty folder with project and local settings only (there were none); tools: the playset MCP server plus Read, Write, Edit, Glob, Grep.

Images the agent looked at are left out here; the raw session is in `transcript.jsonl.gz`.

---

**Person:** Use playset to make a game where I fly a little spaceship through an asteroid field to reach a space station, then export it as a web page.

`ToolSearch` {"query": "select:mcp__playset__guide,mcp__playset__new_game,mcp__playset__check,mcp__playset__playtest,mcp__playset__screenshot,mcp__playset__clip,mcp__playset__export_web,mcp__playset__api_search,mcp__playset__run_steps"}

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
- Errors point at your line: `game.js:12:5: g.spawn: unknown prefab "tre". Did you mean "tree"?`.
  A runtime error freezes the game with the message on screen until you save a fix.

## World

'''js
g.world({ sky: "sunset", ground: "grass", fog: 0.5 })
g.world({ ground: fal
... (21447 more characters)
```

</details>

`playset.new_game` {"path": "space-run.js", "genre": "flyer"}

<details><summary>result</summary>

```text
{"genre":"flyer","path":"space-run.js"}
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
... (1547 more characters)
```

</details>

`Read` {"file_path": "/tmp/gallery/space-run/space-run.js"}

<details><summary>result</summary>

```text
1	g.title("Ring Run", { goal: "Fly through the golden rings to the finish" })
2	g.world({ terrain: "island" })
3	const plane = g.spawn("plane_vehicle", { at: [0, 20, -45], control: "flyer", tag: "player" })
4	const path = i => [Math.sin(i * 0.55) * 18, 20 + Math.sin(i * 0.9) * 5, i * 40]
5	for (let i = 0; i < 9; i++) g.spawn("torus", { at: path(i), params: { size: [8, 0.6, 8], thickness: 0.3 }, rot: [90, 0, 0], color: "gold", glow: 0.6, tag: ["ring", "trigger"] })
6	g.spawn("torus", { at: path(9), params: { size: [11, 0.8, 11], thickness: 0.45 }, rot: [90, 0, 0], color: "lime", glow: 0.6, tag: "goal" })
7	const passed = new Set()
8	g.onTouch("player", "ring", (p, ring) => {
9	  if (passed.has(ring.id)) return
10	  passed.add(ring.id)
11	  g.score += 1
12	  ring.color = "mint"
13	  ring.emissive = 0.3
14	  g.sfx("gem", { pitch: 1 + passed.size * 0.08 })
15	  g.fx("sparkle", ring.pos)
16	})
17	g.countdown(50, () => g.lose("Out of time"))
18
```

</details>

`Write` writes `/tmp/gallery/space-run/space-run.js`

```js
g.title("Space Run", { goal: "Dodge the asteroids and dock with the space station" })
g.world({ sky: "space", ground: false, bloom: 0.6, killY: -200 })

const density = g.tune("asteroids", 70, { min: 30, max: 140 })
const fieldLength = g.tune("distance", 360, { min: 200, max: 600 })

const ship = g.spawn("spaceship", { at: [0, 20, -20], control: { type: "flyer", speed: 16 }, tag: "player", params: { color: "dodgerblue" } })
g.health = 3; g.maxHealth = 3

// Backdrop planets
g.spawn("planet", { at: [-160, 40, fieldLength * 0.6], size: 90, params: { variant: 0 }, body: "none" })
g.spawn("planet", { at: [140, -30, fieldLength + 120], size: 50, params: { variant: 2 }, body: "none" })

// Asteroid field: a tube of rocks between the start and the station
for (let i = 0; i < density; i++) {
  const z = g.rand(20, fieldLength - 30)
  const a = g.rand(360), r = g.rand(0, 22)
  const at = [Math.cos(g.rad(a)) * r, 20 + Math.sin(g.rad(a)) * r * 0.7, z]
  const size = g.rand(2.5, 7)
  const rock = g.spawn("asteroid", { at, size, tag: "hazard", spin: g.rand(-40, 40), seed: i, params: { color: g.pick(["slategray", "dimgray", "rosybrown"]) } })
  if (g.chance(0.3)) g.tween(rock, { move: [g.rand(-6, 6), g.rand(-3, 3), 0] }, { time: g.rand(2, 4), ease: "sineInOut", loop: "yoyo" })
}
// Decorative rocks outside the lane
for (let i = 0; i < 60; i++) {
  const z = g.rand(-20, fieldLength + 40), a = g.rand(360), r = g.rand(40, 90)
  g.spawn("asteroid", { at: [Math.cos(g.rad(a)) * r, 20 + Math.sin(g.rad(a)) * r, z], size: g.rand(5, 16), spin: g.rand(-15, 15), seed: 100 + i, body: "none" })
}

// Energy cells along the way
for (let i = 1; i <= 8; i++) {
  const z = i * (fieldLength - 40) / 9
  g.spawn("gem", { at: [Math.sin(i * 1.3) * 8, 20 + Math.cos(i * 0.9) * 4, z], size: 1.5, tag: "pickup", spin: 120, bob: 0.3, emissive: 1.5, params: { color: "cyan" } })
}

// The space station and its docking zone
g.spawn("space_station", { at: [0, 20, fieldLength + 20], size: 26 })
g.spawn("sphere", { at: [0, 20, fieldLength], size: 9, color: "lime", emissive: 1.2, glass: true, tag: "goal", label: "DOCK" })
g.light([0, 20, fieldLength], { color: "lime", intensity: 4, range: 30 })

ship.onHit(() => { g.shake(0.5); g.fx("debris", ship.pos); g.sfx("small_explosion"); g.flash("red", 0.15, 0.4) })
g.onWin(() => g.fx("confetti", ship.pos))
g.onUpdate(() => {
  const left = Math.max(0, Math.round(fieldLength - ship.z))
  g.ui.text("Station " + left + " m", { at: "top", size: 26 })
  g.metric("distance_left", left)
})
g.countdown(75, () => g.lose("Oxygen ran out"))
g.music("epic")
```

<details><summary>result</summary>

```text
The file /tmp/gallery/space-run/space-run.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

`playset.check` {"path": "space-run.js"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-space-run/63f271aa-9069-40ae-b4a6-4f4343172902/tool-results/mcp-playset-blob-1797970535377-s5sl75.png]
{"beatable":false,"bot":"flyer","caps":{"accel":20,"body_height":1.53,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":8.888889,"run_speed":16,"top_speed":16},"findings":[{"code":"unknown_color","fix":"known color names: red, crimson, orange, amber, yellow, gold, lime, grass, green, forest, mint, teal, cyan, sky, blue, navy, indigo, violet, purple, plum, pink, rose, brown, wood, ...","line":7,"message":"line 7: unknown color \"dodgerblue\"","severity":"error"},{"code":"unknown_api","fix":"did you mean g.health?","line":8,"message":"line 8: g.maxHealth is not part of the API","severity":"warning"},{"code":"unknown_api","fix":"did you mean g.ray?","line":18,"message":"line 18: g.rad is not part of the API","severity":"warning"},{"code":"unknown_api","fix":"did you mean g.win?","line":41,"message":"line 41: g.onWin is not part of the API","severity":"warning"},{"at":[0,20.90382,-19.943125],"code":"camera_sky","fix":"lose or respawn as soon as the player drops below the level, or keep the camera above the player looking down at the ground","message":"holding S (back toward the camera) from the start leaves only sky in view for 1.3 s from 0.0 s: player at (0.0, 20.9, -19.9), camera at (0.0, 23.0, -29.8)","severity":"warning"}],"game":"space-run.js","genre":"flyer","goal":"Dodge the asteroids and dock with the space station","loaded":true,"runs":3,"sim_seconds":14.866695,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[{"line":4,"max":140,"min":30,"name":"asteroids","value":70},{"line":5,"max":600,"min":200,"name":"distance","value":360}],"verdict":"NOT ok: 1 error, 4 warnings; fix the errors first","wall_ms":1263.1606}
```

</details>

**Claude:** Building the game now; fixing a few API errors from the first check and removing the stray clouds.

`Edit` {"replace_all": false, "file_path": "/tmp/gallery/space-run/space-run.js", "old_string": "params: { color: \"dodgerblue\" } })\ng.health = 3; g.maxHealth = 3", "new_string": "params: { color: \"sky\" } })\nconst rad = d => d * Math.PI / 180"}

<details><summary>result</summary>

```text
The file /tmp/gallery/space-run/space-run.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

`Edit` {"replace_all": false, "file_path": "/tmp/gallery/space-run/space-run.js", "old_string": "g.onWin(() => g.fx(\"confetti\", ship.pos))\n", "new_string": ""}

<details><summary>result</summary>

```text
The file /tmp/gallery/space-run/space-run.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

`Edit` {"replace_all": false, "file_path": "/tmp/gallery/space-run/space-run.js", "old_string": "bloom: 0.6, killY: -200 })", "new_string": "bloom: 0.6, clouds: false, killY: -200 })"}

<details><summary>result</summary>

```text
The file /tmp/gallery/space-run/space-run.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

`Edit` {"replace_all": false, "file_path": "/tmp/gallery/space-run/space-run.js", "old_string": "{ at: \"top\", size: 26 })", "new_string": "{ at: \"bottom\", y: -30, size: 26 })"}

<details><summary>result</summary>

```text
The file /tmp/gallery/space-run/space-run.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

**Claude:** Now replace `g.rad` uses with the local helper.

`Edit` {"replace_all": true, "file_path": "/tmp/gallery/space-run/space-run.js", "old_string": "g.rad(", "new_string": "rad("}

<details><summary>result</summary>

```text
The file /tmp/gallery/space-run/space-run.js has been updated. All occurrences were successfully replaced. (file state is current in your context — no need to Read it back)
```

</details>

`playset.check` {"path": "space-run.js"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-space-run/63f271aa-9069-40ae-b4a6-4f4343172902/tool-results/mcp-playset-blob-1797970545020-ktq1mm.png]
{"beatable":false,"bot":"flyer","caps":{"accel":20,"body_height":1.53,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":8.888889,"run_speed":16,"top_speed":16},"findings":[{"at":[0,20.90382,-19.943125],"code":"camera_sky","fix":"lose or respawn as soon as the player drops below the level, or keep the camera above the player looking down at the ground","message":"holding S (back toward the camera) from the start leaves only sky in view for 1.3 s from 0.0 s: player at (0.0, 20.9, -19.9), camera at (0.0, 23.0, -29.8)","severity":"warning"}],"game":"space-run.js","genre":"flyer","goal":"Dodge the asteroids and dock with the space station","loaded":true,"runs":3,"sim_seconds":14.866695,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[{"line":4,"max":140,"min":30,"name":"asteroids","value":70},{"line":5,"max":600,"min":200,"name":"distance","value":360}],"verdict":"ok (1 warning); next: playtest for win rates and difficulty","wall_ms":1257.4476}
```

</details>

**Claude:** Clouds below are still there; let me look up how to remove the cloud sea.

`playset.api_search` {"query": "clouds"}

<details><summary>result</summary>

```text
planet (space): planet, pivot at the centre: 0 ringed gas giant with a storm spot, 1 ringed ice giant, 2 earthlike with clouds and ice caps, 3 lava world; params seed, variant 0-3, color, radius, ring. g.spawn("planet", { at: [0, 0, 0], size: 14.1 })  // as built 13.4 x 6.0 x 14.1 m (w h d)
AGENTS.md:49: g.world({ ground: false })                            // sky islands: haze and a sea of clouds below, no hacks needed
AGENTS.md:66: | look | `bloom`, `outline`, `toon`, `exposure`, `saturation`, `contrast`, `vignette`, `ao`, `clouds`, `stars`, `skyColor`, `horizon`, `shadowDistance` |
```

</details>

`Edit` {"replace_all": false, "file_path": "/tmp/gallery/space-run/space-run.js", "old_string": "clouds: false, killY", "new_string": "clouds: false, decor: false, killY"}

<details><summary>result</summary>

```text
The file /tmp/gallery/space-run/space-run.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

`playset.check` {"path": "space-run.js"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-space-run/63f271aa-9069-40ae-b4a6-4f4343172902/tool-results/mcp-playset-blob-1797970550255-vlkaqy.png]
{"beatable":false,"bot":"flyer","caps":{"accel":20,"body_height":1.53,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":8.888889,"run_speed":16,"top_speed":16},"findings":[{"at":[0,20.90382,-19.943125],"code":"camera_sky","fix":"lose or respawn as soon as the player drops below the level, or keep the camera above the player looking down at the ground","message":"holding S (back toward the camera) from the start leaves only sky in view for 1.3 s from 0.0 s: player at (0.0, 20.9, -19.9), camera at (0.0, 23.0, -29.8)","severity":"warning"},{"code":"mostly_sky","fix":"follow the player with g.camera.follow(player, { distance: 8, height: 4 }) or point the camera at the level","message":"only 11 % of the frame at 1.0 s shows anything but sky","severity":"warning","why":["camera at (0.3, 27.0, -14.8) looking at (2.5, 25.4, 2.3)"]}],"game":"space-run.js","genre":"flyer","goal":"Dodge the asteroids and dock with the space station","loaded":true,"runs":3,"sim_seconds":14.866695,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[{"line":4,"max":140,"min":30,"name":"asteroids","value":70},{"line":5,"max":600,"min":200,"name":"distance","value":360}],"verdict":"ok (2 warnings); next: playtest for win rates and difficulty","wall_ms":1209.5372}
```

</details>

**Claude:** That looks like proper space now (the "mostly sky" warning is expected for a space scene). Running bot playtests.

`playset.playtest` {"path": "space-run.js"}

<details><summary>result</summary>

```text
{"beatable":false,"bot":"flyer","caps":{"accel":20,"body_height":1.53,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":8.888889,"run_speed":16,"top_speed":16},"findings":[{"at":[-5.1193194,34.079994,296.49606],"code":"unbeatable","message":"no bot won in 24 runs; best progress 83 % (novice flyer, seed 6) at (-5.1, 34.1, 296.5)","severity":"error","why":["24 of 24 runs lost: \"Oxygen ran out\" (23x)"]},{"at":[7.7084656,23.36144,35.555557],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (7.7, 23.4, 35.6) was never taken in 28 runs (spawned at line 32)","severity":"warning","why":["bots tried 2 times and gave up after 8 s without getting closer; closest 10.2 m, last seen at (4.4, 33.7, 37.3)"]},{"at":[4.124011,19.966192,71.111115],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (4.1, 20.0, 71.1) was never taken in 28 runs (spawned at line 32)","severity":"warning"},{"at":[-5.502129,17.25871,106.666664],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (-5.5, 17.3, 106.7) was never taken in 28 runs (spawned at line 32)","severity":"warning"},{"at":[-7.0676374,17.287966,142.22223],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (-7.1, 17.3, 142.2) was never taken in 28 runs (spawned at line 32)","severity":"warning"},{"at":[1.7209599,20.031816,177.77777],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (1.7, 20.0, 177.8) was never taken in 28 runs (spawned at line 32)","severity":"warning"},{"at":[7.9883466,23.41377,213.33333],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (8.0, 23.4, 213.3) was never taken in 28 runs (spawned at line 32)","severity":"warning"},{"at":[2.5527868,24.874435,248.88889],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (2.6, 24.9, 248.9) was never taken in 28 runs (spawned at line 32)","severity":"warning"},{"
... (7314 more characters)
```

</details>

**Claude:** Bots stall around z≈296 and never collect anything. Let me probe the flight controls directly.

`playset.run_steps` {"path": "space-run.js", "inputs": ".600", "screenshot": true}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-space-run/63f271aa-9069-40ae-b4a6-4f4343172902/tool-results/mcp-playset-blob-1797970563009-655cy0.png]
{"error":null,"events":["  3.17 s  touch spaceship#0 asteroid#32 player|hazard","  3.17 s  hit spaceship#0 asteroid#32 1","  5.90 s  touch spaceship#0 asteroid#25 player|hazard","  5.90 s  hit spaceship#0 asteroid#25 1","  6.50 s  touch spaceship#0 asteroid#53 player|hazard","  7.48 s  touch spaceship#0 asteroid#11 player|hazard","  7.48 s  hit spaceship#0 asteroid#11 1","  7.48 s  died spaceship#0","  8.48 s  respawn spaceship#0"],"score":0,"state":"playing","time":9.80002212524414,"track":[{"t":[0,20,-11.999951362609863],"time":0.5000001788139343},{"t":[0,20,-3.9999589920043945],"time":0.9999997019767761},{"t":[0,20,4.000039100646973],"time":1.4999992847442627},{"t":[0,20,12.000031471252441],"time":1.9999988079071045},{"t":[0,20,20.00008201599121],"time":2.4999983310699463},{"t":[0,20,28.00018882751465],"time":2.999997854232788},{"t":[0,20,34.933528900146484],"time":3.433330774307251},{"t":[0,20,42.933406829833984],"time":3.9333302974700928},{"t":[0,20,50.933284759521484],"time":4.433335781097412},{"t":[0,20,58.933162689208984],"time":4.933342456817627},{"t":[0,20,66.93304443359375],"time":5.433349132537842},{"t":[0,20,74.39959716796875],"time":5.900022029876709},{"t":[0,20,81.86614990234375],"time":6.366694927215576},{"t":[0,20,89.86602783203125],"time":6.866701602935791},{"t":[0,20,97.86590576171875],"time":7.366708278656006},{"t":[0,20,104.79913330078125],"time":7.800047397613525},{"t":[0,20,112.79901123046875],"time":8.300045013427734},{"t":[0,20,-14.933281898498535],"time":8.800037384033203},{"t":[0,20,-6.933289527893066],"time":9.300029754638672},{"t":[0,20,1.066706657409668],"time":9.80002212524414}],"won":false}
```

</details>

**Claude:** The ship auto-flies forward; a death sends you back to the start, which is harsh. Let me watch what the bot does near the end.

`playset.clip` {"path": "space-run.js", "start": 14, "seconds": 12}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-space-run/63f271aa-9069-40ae-b4a6-4f4343172902/tool-results/mcp-playset-blob-1797970572919-9dgab6.png]
{"error":null,"files":[".playset/space-run-clip.gif",".playset/space-run-clip-sheet.png"]}
```

</details>

`Edit` {"replace_all": false, "file_path": "/tmp/gallery/space-run/space-run.js", "old_string": "  const z = g.rand(20, fieldLength - 30)", "new_string": "  const z = g.rand(20, fieldLength - 70)"}

<details><summary>result</summary>

```text
The file /tmp/gallery/space-run/space-run.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

`Edit` edits `/tmp/gallery/space-run/space-run.js`

```js
// Checkpoint beacons: a crash respawns you at the last one you passed
for (let i = 1; i <= 2; i++) {
  g.spawn("torus", { at: [0, 20, i * (fieldLength - 70) / 3], size: [14, 14, 1], rot: [90, 0, 0], color: "orange", emissive: 1, tag: "checkpoint", body: "sensor" })
}

// The space station and its docking zone
```

<details><summary>result</summary>

```text
The file /tmp/gallery/space-run/space-run.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

`Edit` {"replace_all": false, "file_path": "/tmp/gallery/space-run/space-run.js", "old_string": "size: 9, color: \"lime\"", "new_string": "size: 14, color: \"lime\""}

<details><summary>result</summary>

```text
The file /tmp/gallery/space-run/space-run.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

`playset.check` {"path": "space-run.js"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-space-run/63f271aa-9069-40ae-b4a6-4f4343172902/tool-results/mcp-playset-blob-1797970583381-o76ibd.png]
{"beatable":false,"bot":"flyer","caps":{"accel":20,"body_height":1.53,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":8.888889,"run_speed":16,"top_speed":16},"findings":[{"at":[0,20.90382,-19.943125],"code":"camera_sky","fix":"lose or respawn as soon as the player drops below the level, or keep the camera above the player looking down at the ground","message":"holding S (back toward the camera) from the start leaves only sky in view for 1.3 s from 0.0 s: player at (0.0, 20.9, -19.9), camera at (0.0, 23.0, -29.8)","severity":"warning"},{"code":"mostly_sky","fix":"follow the player with g.camera.follow(player, { distance: 8, height: 4 }) or point the camera at the level","message":"only 11 % of the frame at 1.0 s shows anything but sky","severity":"warning","why":["camera at (0.3, 27.0, -14.8) looking at (2.5, 25.4, 2.3)"]}],"game":"space-run.js","genre":"flyer","goal":"Dodge the asteroids and dock with the space station","loaded":true,"runs":3,"sim_seconds":14.866695,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[{"line":4,"max":140,"min":30,"name":"asteroids","value":70},{"line":5,"max":600,"min":200,"name":"distance","value":360}],"verdict":"ok (2 warnings); next: playtest for win rates and difficulty","wall_ms":1228.428}
```

</details>

**Claude:** The checkpoint rings render edge-on; the torus is flat by default, so I'll size it `[14, 1, 14]` before rotating.

`Edit` {"replace_all": false, "file_path": "/tmp/gallery/space-run/space-run.js", "old_string": "size: [14, 14, 1]", "new_string": "size: [14, 1, 14]"}

<details><summary>result</summary>

```text
The file /tmp/gallery/space-run/space-run.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

`playset.playtest` {"path": "space-run.js"}

<details><summary>result</summary>

```text
{"beatable":false,"bot":"flyer","caps":{"accel":20,"body_height":1.53,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":8.888889,"run_speed":16,"top_speed":16},"findings":[{"at":[-5.180218,33.88801,296.25266],"code":"unbeatable","message":"no bot won in 24 runs; best progress 83 % (novice flyer, seed 6) at (-5.2, 33.9, 296.3)","severity":"error","why":["24 of 24 runs lost: \"Oxygen ran out\" (20x)"]},{"at":[7.7084656,23.36144,35.555557],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (7.7, 23.4, 35.6) was never taken in 28 runs (spawned at line 32)","severity":"warning","why":["bots tried 1 times and gave up after 8 s without getting closer; closest 10.4 m, last seen at (3.4, 33.7, 33.3)"]},{"at":[4.124011,19.966192,71.111115],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (4.1, 20.0, 71.1) was never taken in 28 runs (spawned at line 32)","severity":"warning"},{"at":[-5.502129,17.25871,106.666664],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (-5.5, 17.3, 106.7) was never taken in 28 runs (spawned at line 32)","severity":"warning"},{"at":[-7.0676374,17.287966,142.22223],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (-7.1, 17.3, 142.2) was never taken in 28 runs (spawned at line 32)","severity":"warning"},{"at":[1.7209599,20.031816,177.77777],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (1.7, 20.0, 177.8) was never taken in 28 runs (spawned at line 32)","severity":"warning"},{"at":[7.9883466,23.41377,213.33333],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (8.0, 23.4, 213.3) was never taken in 28 runs (spawned at line 32)","severity":"warning"},{"at":[2.5527868,24.874435,248.88889],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (2.6, 24.9, 248.9) was never taken in 28 runs (spawned at line 32)","severity":"warning"},{"at
... (7257 more characters)
```

</details>

**Claude:** Identical results, and the bot sits at y≈34 and never reaches anything at y=20. Let me test climb/dive directly.

`playset.run_steps` {"path": "space-run.js", "inputs": "W60 .30 S120 .30"}

<details><summary>result</summary>

```text
{"error":null,"events":["  3.62 s  touch spaceship#0 asteroid#9 player|hazard","  3.62 s  hit spaceship#0 asteroid#9 1"],"score":0,"state":"playing","time":3.9333302974700928,"track":[{"t":[0,22.733081817626953,-12.155394554138184],"time":0.5000001788139343},{"t":[0,29.08392906188965,-7.000770568847656],"time":0.9999997019767761},{"t":[0,33.411930084228516,-0.9823168516159058],"time":1.4999992847442627},{"t":[0,33.2150993347168,6.428127765655518],"time":1.9999988079071045},{"t":[0,28.562070846557617,12.22868537902832],"time":2.4999983310699463},{"t":[0,22.008955001831055,16.81730842590332],"time":2.999997854232788},{"t":[0,15.455835342407227,21.40593147277832],"time":3.49999737739563},{"t":[0,10.976588249206543,27.08286476135254],"time":3.9333302974700928}],"won":false}
```

</details>

**Claude:** Controls work fine, so the bot is choosing its route. Let me look at where it gets stuck.

`playset.screenshot` {"path": "space-run.js", "at": 30, "angles": "game,side"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-space-run/63f271aa-9069-40ae-b4a6-4f4343172902/tool-results/mcp-playset-blob-1797970604849-251cab.png]
{"error":null,"path":".playset/space-run-shot.png"}
```

</details>

**Claude:** Visuals look good. The default flyer bot keeps circling, so I'll give it a simple policy (steer at the dock and dodge rocks ahead). Checking the bot API first.

`playset.api_search` {"query": "bot"}

<details><summary>result</summary>

```text
g.bot(x)
block (primitive): box, bottom at y=0; params size [x,y,z], color, bevel, roughness, metallic, emissive. g.spawn("block", { at: [0, 0, 0], size: 1.0 })  // as built 1.0 x 1.0 x 1.0 m (w h d)
cylinder (primitive): cylinder, bottom at y=0; params size, color, segments. g.spawn("cylinder", { at: [0, 0, 0], size: 1.0 })  // as built 1.0 x 1.0 x 1.0 m (w h d)
cone (primitive): cone, bottom at y=0; params size, color, segments. g.spawn("cone", { at: [0, 0, 0], size: 1.0 })  // as built 1.0 x 1.0 x 1.0 m (w h d)
capsule (primitive): smooth capsule, bottom at y=0; params size [diameter,height,diameter], color. g.spawn("capsule", { at: [0, 0, 0], size: 1.8 })  // as built 0.8 x 1.8 x 0.8 m (w h d)
prism (primitive): n-sided prism, bottom at y=0; params size, sides, color. g.spawn("prism", { at: [0, 0, 0], size: 1.0 })  // as built 1.0 x 1.0 x 0.9 m (w h d)
robot (character): friendly robot (Biped); params color. g.spawn("robot", { at: [0, 0, 0], size: 1.6 })  // as built 0.8 x 1.6 x 0.5 m (w h d), at is the base
AGENTS.md:24: playset playtest game.js     # bots play it and report
AGENTS.md:70: g.goal("Reach the top without touching lava")   // what winning means, shown and given to bots
AGENTS.md:97: - characters `hero`, `knight`, `robot`, `wizard`, `skeleton`, `slime`, `bat`, `ghost`, `golem`
AGENTS.md:179: place and time. Returns `{ player, rivals }`. Playtest bots drive the player's kart by themselves.
AGENTS.md:195: g.spawn("robot", { control: "twinstick", tag: "player" })     // move + aim with mouse, fire
AGENTS.md:366: g.ui.bar(fuel / 100, { at: "bottom", color: "orange" })
AGENTS.md:372: `center`, `right`, `bottom-left`, `bottom`, `bottom-right`; `x`, `y` offsets and `size` in pixels
AGENTS.md:401: The playtester plays your game with bots and reports whether it can be won, how long it takes,
```

</details>

**Claude:** No observation schema documented, so the policy will read `g.player` and `g.all` directly. Checking which way D turns the yaw:

`playset.run_steps` {"path": "space-run.js", "inputs": "D40"}

<details><summary>result</summary>

```text
{"error":null,"events":[],"score":0,"state":"playing","time":0.6666666865348816,"track":[{"t":[-3.146793842315674,20.227184295654297,-12.683725357055664],"time":0.5000001788139343},{"t":[-5.600100040435791,20.24153709411621,-11.307818412780762],"time":0.6666666865348816}],"won":false}
```

</details>

**Claude:** D steers toward −X (yaw decreasing). Writing the bot policy:

`Edit` edits `/tmp/gallery/space-run/space-run.js`

```js
// Playtest pilot: head for the dock, sidestep the nearest rock ahead
g.bot(() => {
  const p = g.player
  if (!p) return { move: [0, 0] }
  let aim = [0, 20, fieldLength]
  let worst = null, worstD = 1e9
  for (const r of g.all("hazard")) {
    const dz = r.z - p.z
    if (dz < -2 || dz > 30) continue
    const lat = Math.hypot(r.x - p.x, r.y - p.y)
    if (lat < 9 && dz < worstD) { worst = r; worstD = dz }
  }
  if (worst) {
    const ox = p.x - worst.x || 1, oy = p.y - worst.y || 1, l = Math.hypot(ox, oy)
    aim = [p.x + ox / l * 12, p.y + oy / l * 12, p.z + 15]
  }
  const want = Math.atan2(aim[0] - p.x, aim[2] - p.z) * 180 / Math.PI
  let dy = ((want - p.yaw + 540) % 360) - 180
  return { move: [g.clamp(-dy / 20, -1, 1), g.clamp((aim[1] - p.y) / 4, -1, 1)] }
})

g.countdown(75,
```

<details><summary>result</summary>

```text
The file /tmp/gallery/space-run/space-run.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

`playset.playtest` {"path": "space-run.js", "fixes": false}

<details><summary>result</summary>

```text
{"beatable":true,"bot":"flyer","caps":{"accel":20,"body_height":1.53,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":8.888889,"run_speed":16,"top_speed":16},"findings":[{"code":"too_hard","fix":"make the hardest part easier (see the loss and stuck findings), or sweep a g.tune value","message":"even the expert bot wins only 0/8; novice 0/8","severity":"warning"},{"at":[7.7084656,23.36144,35.555557],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (7.7, 23.4, 35.6) was never taken in 32 runs (spawned at line 32)","severity":"warning","why":["bots tried 1 times and gave up after 8 s without getting closer; closest 10.4 m, last seen at (3.4, 33.7, 33.3)"]},{"at":[4.124011,19.966192,71.111115],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (4.1, 20.0, 71.1) was never taken in 32 runs (spawned at line 32)","severity":"warning"},{"at":[-5.502129,17.25871,106.666664],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (-5.5, 17.3, 106.7) was never taken in 32 runs (spawned at line 32)","severity":"warning"},{"at":[-7.0676374,17.287966,142.22223],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (-7.1, 17.3, 142.2) was never taken in 32 runs (spawned at line 32)","severity":"warning"},{"at":[1.7209599,20.031816,177.77777],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (1.7, 20.0, 177.8) was never taken in 32 runs (spawned at line 32)","severity":"warning"},{"at":[7.9883466,23.41377,213.33333],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (8.0, 23.4, 213.3) was never taken in 32 runs (spawned at line 32)","severity":"warning"},{"at":[2.5527868,24.874435,248.88889],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (2.6, 24.9, 248.9) was never taken in 32 runs (spawned at line 32)","severity":"warning"},{"at":[-6.6226115,23.308405,284.44446],"co
... (6913 more characters)
```

</details>

`playset.clip` {"path": "space-run.js", "bot": "script", "start": 18, "seconds": 12}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-space-run/63f271aa-9069-40ae-b4a6-4f4343172902/tool-results/mcp-playset-blob-1797970628417-jncpwm.png]
{"error":null,"files":[".playset/space-run-clip.gif",".playset/space-run-clip-sheet.png"]}
```

</details>

**Claude:** In this run the pilot loses two lives in the dense middle stretch, which is fairly hard. I'll ease it slightly (fewer rocks, more oxygen time) and then export.

`Edit` {"replace_all": false, "file_path": "/tmp/gallery/space-run/space-run.js", "old_string": "\"asteroids\", 70,", "new_string": "\"asteroids\", 55,"}

<details><summary>result</summary>

```text
The file /tmp/gallery/space-run/space-run.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

`Edit` {"replace_all": false, "file_path": "/tmp/gallery/space-run/space-run.js", "old_string": "g.countdown(75,", "new_string": "g.countdown(90,"}

<details><summary>result</summary>

```text
The file /tmp/gallery/space-run/space-run.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

`playset.playtest` {"path": "space-run.js", "bot": "script", "runs": 12, "fixes": false}

<details><summary>result</summary>

```text
{"beatable":true,"bot":"script","caps":{"accel":20,"body_height":1.53,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":8.888889,"run_speed":16,"top_speed":16},"findings":[{"at":[7.7084656,23.36144,35.555557],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (7.7, 23.4, 35.6) was never taken in 40 runs (spawned at line 32)","severity":"warning"},{"at":[1.7209599,20.031816,177.77777],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (1.7, 20.0, 177.8) was never taken in 40 runs (spawned at line 32)","severity":"warning"},{"at":[2.5527868,24.874435,248.88889],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (2.6, 24.9, 248.9) was never taken in 40 runs (spawned at line 32)","severity":"warning"},{"at":[-6.6226115,23.308405,284.44446],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":32,"message":"pickup at (-6.6, 23.3, 284.4) was never taken in 40 runs (spawned at line 32)","severity":"warning"},{"at":[0,20.905,-20.214224],"code":"falls_here","fix":"add a rail or a lip on this edge, or widen the track; raise the follow camera (g.camera.follow(player, { height })) so the turn shows earlier","message":"a first-timer falls off at the edge near (0.0, 20.9, -20.2): 7 of 12 novice runs (good 7/12, expert 7/12), leaving the track at 0 m/s","severity":"warning","why":["the game camera does not show the edge before the marble leaves it"]},{"at":[-22.893759,38.723495,90.206314],"code":"camera_sky","fix":"aim the camera at the ground the player stands on: a higher follow looking down (g.camera.follow(player, { distance, height })), or put scenery or a floor in view","message":"the camera shows only sky in 36 of 40 runs: 21.3 s from 8.3 s (good script, seed 3), player at (-22.9, 38.7, 90.2), camera at (-20.2, 40.5, 80.8)","severity":"warning"}],"game":"space-run.js","genre":"flyer","goal":"Dodge the asteroids and dock with the space station","loaded":true,"run_list":[{"bot":"script","message":"You made it!","outcome":"won","progress":1,"score":0,"seed":1,"skill":"novice","time":27.5},{"bot":"script","falls":1,"fell_at":[[0,20.9,-20.2]],"message":"Out of lives","outcome":"los
... (6654 more characters)
```

</details>

**Claude:** Across 36 runs my simple autopilot docks 17 times (expert 8/12). It never uses boost or brake, so a human should do better. That's a reasonable challenge. Exporting:

`playset.export_web` {"path": "space-run.js", "out": "dist/space-run.html", "title": "Space Run"}

<details><summary>result</summary>

```text
{"out":"dist/space-run.html"}
```

</details>

**Claude:** I built **Space Run** and exported it as a web page: `dist/space-run.html`. It's a single self-contained file you can open straight from disk in a browser. The game source is `space-run.js`.

**How it plays**
- Your blue ship flies forward on its own through an asteroid field about 360 m long, under a starry sky with a ringed gas giant and an Earth-like planet in the background.
- **Controls:** A/D to steer, W/S to climb and dive, Space to boost, Shift to slow down.
- Some of the rocks drift back and forth. Hitting one costs health, with screen shake, debris and a red flash. You have 3 lives.
- Two orange checkpoint rings partway through mean a crash puts you back at the last ring you passed, not at the start.
- Cyan energy cells along the route add to your score. They're optional.
- The last stretch before the station is clear of rocks. Fly into the glowing green **DOCK** sphere in front of the space station to win.
- You have 90 seconds of oxygen, and a readout at the bottom shows how far the station is.

**Testing**
- The engine's built-in flyer bot never won. It flies above the asteroid field and drifts around without heading for the dock.
- So I added a simple autopilot that aims for the dock and swerves around the nearest rock. It reached the station in 17 of 36 runs, and its fastest win took about 25 seconds. Since it never boosts or brakes, a person should do better, but this is still only an estimate of difficulty, not a test with real players.
- The bots rarely picked up the energy cells, so I haven't confirmed that collecting them works smoothly.

The asteroid count (55) and the field length (360 m) are tuning values at the top of `space-run.js`. Change them to make the game harder or easier, then re-export.

