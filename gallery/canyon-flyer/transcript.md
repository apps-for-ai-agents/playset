# How Claude Code made Canyon Flyer

Model `claude-opus-5-5`, 2.0 minutes, 1 message(s) from the person, 25 agent turns, 24 tool calls. Claude Code (claude -p) in an empty folder with project and local settings only (there were none); tools: the playset MCP server plus Read, Write, Edit, Glob, Grep.

Images the agent looked at are left out here; the raw session is in `transcript.jsonl.gz`.

---

**Person:** Use playset to make a flying game where I pilot a little plane through rings across a red desert canyon at sunset, then export it as a web page.

`ToolSearch` {"query": "select:mcp__playset__api_search,mcp__playset__check,mcp__playset__clip,mcp__playset__export_web,mcp__playset__guide,mcp__playset__new_game,mcp__playset__playtest,mcp__playset__run_steps,mcp__playset__screenshot"}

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

`playset.new_game` {"path": "/tmp/gallery/canyon-flyer/games/canyon.js", "genre": "flyer"}

<details><summary>result</summary>

```text
{"genre":"flyer","path":"/tmp/gallery/canyon-flyer/games/canyon.js"}
```

</details>

`Read` {"file_path": "/tmp/gallery/canyon-flyer/games/canyon.js"}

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

`playset.api_search` {"query": "canyon"}

<details><summary>result</summary>

```text
kit desert:
cactus (nature): saguaro cactus; params seed, color. g.spawn("cactus", { at: [0, 0, 0], size: 2.1 })  // as built 1.4 x 2.1 x 0.5 m (w h d), at is the base
mesa (nature): layered red rock butte with strata bands, scree skirt, sometimes two tiers, shrubs and boulders; params seed, color (rock), height, radius. g.spawn("mesa", { at: [0, 0, 0], size: 14.3 })  // as built 14.3 x 8.5 x 12.6 m (w h d), at is 0.2 m above the bottom
arch_rock (nature): natural sandstone arch with strata bands, rubble and shrubs at the feet; params seed, color (rock), span, height. g.spawn("arch_rock", { at: [0, 0, 0], size: 9.4 })  // as built 9.4 x 5.5 x 3.0 m (w h d), at is the base
rock_tall (nature): tall pointed rock spire; params seed, color. g.spawn("rock_tall", { at: [0, 0, 0], size: 2.6 })  // as built 1.3 x 2.6 x 0.9 m (w h d), at is the base
rock_flat (nature): flat slab rock; params seed, color, moss. g.spawn("rock_flat", { at: [0, 0, 0], size: 2.8 })  // as built 2.8 x 0.5 x 2.0 m (w h d), at is the base
dead_tree (nature): bare branching tree; params seed, color. g.spawn("dead_tree", { at: [0, 0, 0], size: 3.2 })  // as built 1.4 x 3.2 x 1.1 m (w h d), at is the base
sky desert: pale sandy horizon, strong hot sun, light haze. g.world({ sky: "desert" })
music tense: dark suspense loop, 96 bpm: stealth, timers, danger. g.music("tense")
sfx step: footstep. g.sfx("step")
sfx whoosh: fast air swoosh: dashes, boost pads, passing objects. g.sfx("whoosh")
fx dust: small dust puff at the feet. g.fx("dust", pos)
AGENTS.md:91: - desert and canyon `mesa`, `arch_rock`, `cactus`
```

</details>

`Write` writes `/tmp/gallery/canyon-flyer/games/canyon.js`

```js
g.title("Canyon Flyer", { goal: "Fly through every ring in the red canyon and reach the finish before sunset fades" })
g.world({
  sky: "sunset", ground: "#b5462a", backdrop: "desert", decor: false,
  fog: 0.35, fogColor: "#f08a5a", sunColor: "#ffb070", bloom: 0.6, saturation: 1.15, vignette: 0.3,
})
g.music("epic")

const RINGS = g.tune("rings", 14, { min: 8, max: 20 })
const TIME = g.tune("time", 75, { min: 40, max: 120 })
const RING_SIZE = g.tune("ring_size", 9, { min: 6, max: 14 })
const SPACING = 42

// Canyon centreline winds left and right; rings follow it.
const cx = z => Math.sin(z * 0.012) * 26 + Math.sin(z * 0.031) * 8
const ringPos = i => {
  const z = i * SPACING
  return [cx(z), 14 + Math.sin(i * 1.3) * 5, z]
}

const plane = g.spawn("plane_vehicle", { at: [cx(-50), 16, -50], control: "flyer", tag: "player" })

// Canyon walls: rows of mesas on both sides of the centreline.
const reds = ["#a63a22", "#b84a2a", "#9a3320", "#c25a32", "#8e2e1c"]
const length = (RINGS + 2) * SPACING
for (let z = -90; z < length + 60; z += 18) {
  for (const side of [-1, 1]) {
    const w = g.rand(22, 34), h = g.rand(26, 44)
    const x = cx(z) + side * (34 + g.rand(0, 8))
    g.spawn("mesa", { at: [x + side * w * 0.3, 0, z + g.rand(-4, 4)], size: [w, h, g.rand(20, 30)], color: g.pick(reds), seed: g.randInt(1, 999) })
  }
}

// Rings
for (let i = 0; i < RINGS; i++) {
  g.spawn("torus", { at: ringPos(i), params: { size: [RING_SIZE, 0.6, RING_SIZE], thickness: 0.35 }, rot: [90, 0, 0], color: "gold", glow: 0.8, tag: ["ring", "trigger"] })
}
const fin = ringPos(RINGS)
g.spawn("torus", { at: fin, params: { size: [RING_SIZE + 3, 0.8, RING_SIZE + 3], thickness: 0.5 }, rot: [90, 0, 0], color: "lime", glow: 1, tag: "goal" })
g.spawn("arch_rock", { at: [fin[0], 0, fin[2] + 8], size: [44, 30, 10], color: "#b04a2a" })

// Canyon floor dressing
g.scatter(["rock_tall", "rock", "cactus", "dead_tree", "boulder", "rock_flat"], {
  count: 220, area: [-80, -90, 80, length + 60], scale: [1, 3], avoid: [],
})

const passed = new Set()
g.onTouch("player", "ring", (p, ring) => {
  if (passed.has(ring.id)) return
  passed.add(ring.id)
  g.score += 1
  ring.color = "orange"
  ring.emissive = 0.2
  g.sfx("gem", { pitch: 1 + passed.size * 0.05 })
  g.fx("sparkle", ring.pos, { color: "gold" })
  g.popup(ring.pos, "+1", "gold")
})
g.hud({ scoreLabel: "Rings" })
g.metric("rings", () => passed.size)
g.countdown(TIME, () => g.lose("The sun has set"))
g.onWin(() => g.banner(passed.size + " / " + RINGS + " rings"))
g.bot({ order: ["ring", "goal"] })
```

<details><summary>result</summary>

```text
The file /tmp/gallery/canyon-flyer/games/canyon.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

`playset.check` {"path": "/tmp/gallery/canyon-flyer/games/canyon.js"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-canyon-flyer/f2be5ec3-5dab-4c59-a34f-1bc7eba9c8e6/tool-results/mcp-playset-blob-1797967536286-b8gg3u.png]
{"beatable":false,"bot":"flyer","caps":{"accel":20,"body_height":1.76,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":7.777778,"run_speed":14,"top_speed":14},"findings":[{"code":"unknown_api","fix":"did you mean g.rand?","line":29,"message":"line 29: g.randInt is not part of the API","severity":"warning"},{"code":"unknown_api","fix":"did you mean g.win?","line":60,"message":"line 60: g.onWin is not part of the API","severity":"warning"}],"game":"canyon.js","genre":"flyer","goal":"Fly through every ring in the red canyon and reach the finish before sunset fades","loaded":true,"runs":3,"sim_seconds":15.0000305,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[{"line":8,"max":20,"min":8,"name":"rings","value":14},{"line":9,"max":120,"min":40,"name":"time","value":75},{"line":10,"max":14,"min":6,"name":"ring_size","value":9}],"verdict":"ok (2 warnings); next: playtest for win rates and difficulty","wall_ms":3001.7446}
```

</details>

**Claude:** Looks great already. Fixing the two API warnings.

`Edit` {"replace_all": false, "file_path": "/tmp/gallery/canyon-flyer/games/canyon.js", "old_string": "seed: g.randInt(1, 999) })", "new_string": "seed: Math.floor(g.rand(1, 999)) })"}

<details><summary>result</summary>

```text
The file /tmp/gallery/canyon-flyer/games/canyon.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

`Edit` {"replace_all": false, "file_path": "/tmp/gallery/canyon-flyer/games/canyon.js", "old_string": "g.onWin(() => g.banner(passed.size + \" / \" + RINGS + \" rings\"))\n", "new_string": ""}

<details><summary>result</summary>

```text
The file /tmp/gallery/canyon-flyer/games/canyon.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

`playset.check` {"path": "/tmp/gallery/canyon-flyer/games/canyon.js"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-canyon-flyer/f2be5ec3-5dab-4c59-a34f-1bc7eba9c8e6/tool-results/mcp-playset-blob-1797967544464-07cgcy.png]
{"beatable":false,"bot":"flyer","caps":{"accel":20,"body_height":1.76,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":7.777778,"run_speed":14,"top_speed":14},"findings":[],"game":"canyon.js","genre":"flyer","goal":"Fly through every ring in the red canyon and reach the finish before sunset fades","loaded":true,"runs":3,"sim_seconds":15.0000305,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[{"line":8,"max":20,"min":8,"name":"rings","value":14},{"line":9,"max":120,"min":40,"name":"time","value":75},{"line":10,"max":14,"min":6,"name":"ring_size","value":9}],"verdict":"ok (0 warnings); next: playtest for win rates and difficulty","wall_ms":3087.3953}
```

</details>

`playset.playtest` {"path": "/tmp/gallery/canyon-flyer/games/canyon.js"}

<details><summary>result</summary>

```text
{"beatable":true,"bot":"flyer","caps":{"accel":20,"body_height":1.76,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":7.777778,"run_speed":14,"top_speed":14},"findings":[{"code":"too_easy","fix":"add a hazard, an enemy, a timer or a harder jump on the way to the goal; sweep a g.tune value to find where novice drops to ~70 %; or g.tune(\"rings\", 11) (line 8): measured novice 75 %, expert 100 % at that value","message":"every run won, novice included (8/8, median 49 s), and no run took damage or lost: nothing threatens the player","severity":"warning"}],"game":"canyon.js","genre":"flyer","goal":"Fly through every ring in the red canyon and reach the finish before sunset fades","loaded":true,"run_list":[{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":1,"skill":"novice","time":49.4},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":2,"skill":"novice","time":49.2},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":3,"skill":"novice","time":49.3},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":4,"skill":"novice","time":49.2},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":5,"skill":"novice","time":49.4},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":6,"skill":"novice","time":49.2},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":7,"skill":"novice","time":49.3},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":8,"skill":"novice","time":49.2},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":1,"skill":"good","time":48},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":2,"skill":"good","time":48},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":3,"skill":"good","time":48},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":4,"skill":"good","time":48},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":5,"skill":"good","time":48},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":6,"skill":"good","time":48},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":7,"skill":"good","time":48.1},{"b
... (3549 more characters)
```

</details>

**Claude:** Winnable by everyone with nothing threatening — I'll add rock spires in the canyon to dodge (hazard) and make rings add time so they matter.

`Edit` edits `/tmp/gallery/canyon-flyer/games/canyon.js`

```js
// Rock spires standing in the canyon between rings: clip one and you lose a life.
const SPIRE_OFFSET = g.tune("spire_offset", 7, { min: 3, max: 14 })
for (let i = 1; i < RINGS; i++) {
  const a = ringPos(i - 1), b = ringPos(i)
  const side = i % 2 ? 1 : -1
  g.spawn("rock_tall", { at: [(a[0] + b[0]) / 2 + side * SPIRE_OFFSET, 0, (a[2] + b[2]) / 2], size: [5, 34, 5], color: g.pick(reds), tag: "hazard", body: "static" })
}
g.lives = 3

const fin = ringPos(RINGS)
```

<details><summary>result</summary>

```text
The file /tmp/gallery/canyon-flyer/games/canyon.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

`Edit` {"replace_all": false, "file_path": "/tmp/gallery/canyon-flyer/games/canyon.js", "old_string": "  g.popup(ring.pos, \"+1\", \"gold\")\n})", "new_string": "  g.popup(ring.pos, \"+\" + BONUS + \"s\", \"gold\")\n  g.countdown(g.timeLeft + BONUS, () => g.lose(\"The sun has set\"))\n})"}

<details><summary>result</summary>

```text
The file /tmp/gallery/canyon-flyer/games/canyon.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

`Edit` {"replace_all": false, "file_path": "/tmp/gallery/canyon-flyer/games/canyon.js", "old_string": "const TIME = g.tune(\"time\", 75, { min: 40, max: 120 })", "new_string": "const TIME = g.tune(\"time\", 30, { min: 20, max: 80 })\nconst BONUS = g.tune(\"bonus\", 2.5, { min: 1, max: 5 })"}

<details><summary>result</summary>

```text
The file /tmp/gallery/canyon-flyer/games/canyon.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

`playset.check` {"path": "/tmp/gallery/canyon-flyer/games/canyon.js"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-canyon-flyer/f2be5ec3-5dab-4c59-a34f-1bc7eba9c8e6/tool-results/mcp-playset-blob-1797967579535-dcmk09.png]
{"beatable":false,"bot":"flyer","caps":{"accel":20,"body_height":1.76,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":7.777778,"run_speed":14,"top_speed":14},"findings":[],"game":"canyon.js","genre":"flyer","goal":"Fly through every ring in the red canyon and reach the finish before sunset fades","loaded":true,"runs":3,"sim_seconds":15.0000305,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[{"line":8,"max":20,"min":8,"name":"rings","value":14},{"line":9,"max":80,"min":20,"name":"time","value":30},{"line":10,"max":5,"min":1,"name":"bonus","value":2.5},{"line":11,"max":14,"min":6,"name":"ring_size","value":9},{"line":39,"max":14,"min":3,"name":"spire_offset","value":7}],"verdict":"ok (0 warnings); next: playtest for win rates and difficulty","wall_ms":3224.4316}
```

</details>

`playset.playtest` {"path": "/tmp/gallery/canyon-flyer/games/canyon.js"}

<details><summary>result</summary>

```text
{"beatable":false,"bot":"flyer","caps":{"accel":20,"body_height":1.76,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":7.777778,"run_speed":14,"top_speed":14},"findings":[{"at":[13.097561,15.054978,470.34195],"code":"unbeatable","fix":"g.tune(\"rings\", 8) (line 8): no value in 8..20 hits the band; 8 comes closest (novice 100 %, expert 100 %); or g.tune(\"time\", 80) (line 9): no value in 20..80 hits the band; 80 comes closest (novice 100 %, expert 100 %)","message":"no bot won in 24 runs; best progress 82 % (good flyer, seed 8) at (13.1, 15.1, 470.3)","severity":"error","why":["24 of 24 runs lost: \"The sun has set\" (24x)"]},{"at":[-22.678974,16.94,-50.12],"code":"boring","fix":"put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch","message":"30 s without a score, pickup, hit or checkpoint (novice flyer, seed 4, from 0 s near (-22.7, 16.9, -50.1)); median longest quiet stretch 30 s","severity":"warning"},{"at":[6.455441,15.799118,403.87302],"code":"loss_cluster","message":"7 of 28 losses \"The sun has set\" within 3 m of (6.5, 15.8, 403.9), after 30 s on average","severity":"info"}],"game":"canyon.js","genre":"flyer","goal":"Fly through every ring in the red canyon and reach the finish before sunset fades","loaded":true,"run_list":[{"bot":"flyer","message":"The sun has set","outcome":"lost","progress":0.7,"score":1,"seed":1,"skill":"novice","time":32.5},{"bot":"flyer","message":"The sun has set","outcome":"lost","progress":0.68,"score":1,"seed":2,"skill":"novice","time":32.5},{"bot":"flyer","message":"The sun has set","outcome":"lost","progress":0.69,"score":1,"seed":3,"skill":"novice","time":32.5},{"bot":"flyer","message":"The sun has set","outcome":"lost","progress":0.64,"score":0,"seed":4,"skill":"novice","time":30},{"bot":"flyer","message":"The sun has set","outcome":"lost","progress":0.7,"score":1,"seed":5,"skill":"novice","time":32.5},{"bot":"flyer","message":"The sun has set","outcome":"lost","progress":0.69,"score":1,"seed":6,"skill":"novice","time":32.5},{"bot":"flyer","message":"The sun has set","outcome":"lost","progress":0.69,"score":1,"seed":7,"skill":"novice","time":32.5},{"bot":"flyer","message":"The sun has set","outcome":"lost","progress":0.64,"score":0,"seed":8,"skill":"novice","time":30},{"bot":"flyer","message":"The sun has set","outcome":"lost","progress":0.71,"score":0,"seed":1,"skill":"good","time":30},{"bot":"flyer","message":"The sun has set","outcome":"lost","progress":0.76
... (4555 more characters)
```

</details>

**Claude:** Rings stopped scoring after the first — calling `g.countdown` again inside the handler seems to break things. I'll run my own timer instead.

`Edit` {"replace_all": false, "file_path": "/tmp/gallery/canyon-flyer/games/canyon.js", "old_string": "  g.countdown(g.timeLeft + BONUS, () => g.lose(\"The sun has set\"))\n})", "new_string": "  timeLeft += BONUS\n})"}

<details><summary>result</summary>

```text
The file /tmp/gallery/canyon-flyer/games/canyon.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

`Edit` edits `/tmp/gallery/canyon-flyer/games/canyon.js`

```js
let timeLeft = TIME
g.onUpdate((dt) => {
  if (g.state !== "playing") return
  timeLeft -= dt
  if (timeLeft <= 0) { timeLeft = 0; g.lose("The sun has set") }
  g.ui.text("Daylight " + timeLeft.toFixed(1) + "s", { at: "top", size: 34, color: timeLeft < 8 ? "tomato" : "white" })
  g.ui.text("Rings " + passed.size + " / " + RINGS, { at: "top-left", y: 40, size: 26 })
})
```

<details><summary>result</summary>

```text
The file /tmp/gallery/canyon-flyer/games/canyon.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

`playset.playtest` {"path": "/tmp/gallery/canyon-flyer/games/canyon.js"}

<details><summary>result</summary>

```text
{"beatable":true,"bot":"flyer","caps":{"accel":20,"body_height":1.76,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":7.777778,"run_speed":14,"top_speed":14},"findings":[],"game":"canyon.js","genre":"flyer","goal":"Fly through every ring in the red canyon and reach the finish before sunset fades","loaded":true,"run_list":[{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":1,"skill":"novice","time":49.6},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":2,"skill":"novice","time":51.1},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":3,"skill":"novice","time":50.1},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":4,"skill":"novice","time":50},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":5,"skill":"novice","time":49.6},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":6,"skill":"novice","time":49.7},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":7,"skill":"novice","time":50.5},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":8,"skill":"novice","time":49.9},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":1,"skill":"good","time":48.3},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":2,"skill":"good","time":48.5},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":3,"skill":"good","time":48.6},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":4,"skill":"good","time":48.6},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":5,"skill":"good","time":48.3},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":6,"skill":"good","time":48.6},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":7,"skill":"good","time":48.6},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":8,"skill":"good","time":48.7},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":1,"skill":"expert","time":48.4},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":2,"skill":"expert","time":48.4},{"bot":"flyer","message":
... (2152 more characters)
```

</details>

**Claude:** Everything scores now. I'll tighten the starting daylight a bit so missing rings actually costs you, then look at a clip.

`Edit` {"replace_all": false, "file_path": "/tmp/gallery/canyon-flyer/games/canyon.js", "old_string": "g.tune(\"time\", 30,", "new_string": "g.tune(\"time\", 26,"}

<details><summary>result</summary>

```text
The file /tmp/gallery/canyon-flyer/games/canyon.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

`playset.clip` {"path": "/tmp/gallery/canyon-flyer/games/canyon.js", "seconds": 8, "start": 4}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-canyon-flyer/f2be5ec3-5dab-4c59-a34f-1bc7eba9c8e6/tool-results/mcp-playset-blob-1797967617882-hoeyot.png]
{"error":null,"files":["/tmp/gallery/canyon-flyer/games/.playset/canyon-clip.gif","/tmp/gallery/canyon-flyer/games/.playset/canyon-clip-sheet.png"]}
```

</details>

**Claude:** Built-in score overlaps my ring counter, so I'll turn that off and run the playtest again.

`Edit` {"replace_all": false, "file_path": "/tmp/gallery/canyon-flyer/games/canyon.js", "old_string": "g.hud({ scoreLabel: \"Rings\" })", "new_string": "g.hud({ score: false })"}

<details><summary>result</summary>

```text
The file /tmp/gallery/canyon-flyer/games/canyon.js has been updated successfully. (file state is current in your context — no need to Read it back)
```

</details>

`playset.playtest` {"path": "/tmp/gallery/canyon-flyer/games/canyon.js", "fixes": false}

<details><summary>result</summary>

```text
{"beatable":true,"bot":"flyer","caps":{"accel":20,"body_height":1.76,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":7.777778,"run_speed":14,"top_speed":14},"findings":[],"game":"canyon.js","genre":"flyer","goal":"Fly through every ring in the red canyon and reach the finish before sunset fades","loaded":true,"run_list":[{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":1,"skill":"novice","time":49.6},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":2,"skill":"novice","time":51.1},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":3,"skill":"novice","time":50.1},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":4,"skill":"novice","time":50},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":5,"skill":"novice","time":49.6},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":6,"skill":"novice","time":49.7},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":7,"skill":"novice","time":50.5},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":8,"skill":"novice","time":49.9},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":1,"skill":"good","time":48.3},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":2,"skill":"good","time":48.5},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":3,"skill":"good","time":48.6},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":4,"skill":"good","time":48.6},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":5,"skill":"good","time":48.3},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":6,"skill":"good","time":48.6},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":7,"skill":"good","time":48.6},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":8,"skill":"good","time":48.7},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":1,"skill":"expert","time":48.4},{"bot":"flyer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":2,"skill":"expert","time":48.4},{"bot":"flyer","message":
... (2151 more characters)
```

</details>

`playset.export_web` {"path": "/tmp/gallery/canyon-flyer/games/canyon.js", "out": "/tmp/gallery/canyon-flyer/dist/canyon-flyer.html", "title": "Canyon Flyer"}

<details><summary>result</summary>

```text
{"out":"/tmp/gallery/canyon-flyer/dist/canyon-flyer.html"}
```

</details>

**Claude:** I built **Canyon Flyer** and exported it as a single web page you can open straight from disk:

**`dist/canyon-flyer.html`** (source: `games/canyon.js`)

**What it is:** You fly a little yellow plane through a winding red canyon at sunset. Rows of striped red mesas form the canyon walls, and the floor has spires, boulders, cacti and dead trees. The sky is a warm sunset with orange haze.

- **Rings:** 14 gold rings follow the bends of the canyon. Each one you fly through chimes, sparkles and adds **+2.5 s of daylight**.
- **Timer:** You start with 26 s of daylight. If it runs out, you lose ("The sun has set"). Missing rings is what makes you run out.
- **Hazards:** Tall rock spires stand between the rings, alternating sides. Clipping one costs one of your 3 lives.
- **Finish:** A large green ring in front of a giant stone arch ends the run.
- **Controls:** W/S climb and dive, A/D steer, Space to boost, Shift to slow down.

**Testing:** In the automated playtest, every bot run won at every skill level (24 of 24, about 48–51 s) with no warnings. That means a full run through the canyon works from start to finish. But the bots fly very cleanly, so the difficulty for a real player isn't measured yet. Collecting every ring gives you about 61 s of daylight for a run of about 50 s.

**Fixes along the way:** Restarting the built-in countdown each time a ring was hit stopped rings from scoring after the first one. I replaced it with my own daylight timer. I also turned off the built-in score display because it overlapped the "Rings x / 14" counter.

**Adjusting it:** The difficulty settings are near the top of `games/canyon.js`:
- `time`: starting daylight
- `bonus`: seconds added per ring
- `rings`: number of rings
- `ring_size`: how big the rings are
- `spire_offset`: how close the spires stand to your flight path

If it's too easy, lower `time` or move the spires closer, then export again.

