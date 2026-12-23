# How Claude Code made Canyon Ringrunner

Model `claude-opus-5-5`, 1.9 minutes, 1 message(s) from the person, 20 agent turns, 19 tool calls. Claude Code (claude -p) in a new empty folder with no settings, CLAUDE.md, memory or skills; its only tools were the playset MCP server's.

Images the agent looked at are left out here; the raw session is in `transcript.jsonl.gz`.

---

**Person:** Use playset to make a flying game where I pilot a little plane through rings across a red desert canyon at sunset, then export it as a web page.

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

`playset.new_game` {"path": "games/canyon.js", "genre": "flyer"}

<details><summary>result</summary>

```text
wrote games/canyon.js (flyer starter, 17 lines). Next: check, then playtest, then screenshot.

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
AGENTS.md:100: - desert and canyon `mesa`, `arch_rock`, `cactus`
```

</details>

`playset.write_file` {"path": "games/canyon.js", "content": "g.title(\"Canyon Ringrunner\", {\n  goal: \"Fly through the golden rings down the red canyon and reach the green finish ring\",\n})\ng.world({\n  sky: \"sunset\",\n  ground: \"#b5532e\",\n  backdrop: \"desert\",\n  fog: 0.35,\n  fogColor: \"#e07a4a\",\n  sunColor: \"#ffb070\",\n  bloom: 0.6,\n  decor: false,\n})\n\nconst ringCount = g.tune(\"rings\", 12, { m
... (2456 more characters)

<details><summary>result</summary>

```text
wrote games/canyon.js (84 lines). Next: check.
```

</details>

`playset.check` {"path": "games/canyon.js"}

<details><summary>result</summary>

```text
canyon.js: ok (1 warning); next: playtest for win rates and difficulty
  ran      3 runs (flyer bot) in 3.8 s, 18 s of play
  goal     Fly through the golden rings down the red canyon and reach the green finish ring
  player   speed 14.0 m/s
  warning  goal_overshoot: flying on past the goal (boost held, passing 12 m to its side), the player is 106 m beyond it at 48.7 s and the game is still running: nothing ends the run, turns the player back or shows the way back
           fix: when the player passes the goal, end the run (g.lose("You missed the station")) or turn them back with a visible guide, or make the goal a gate wider than the route so passing it counts

[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-canyon-flyer/651d6494-e8ce-4c68-9295-d37a10d8a595/tool-results/mcp-playset-blob-1798043820613-unhn80.png]
```

</details>

`playset.edit_file` {"path": "games/canyon.js", "old_text": "g.onWin(() => ", "new_text": "// crossing the finish line counts if you are anywhere near the green ring; flying wide past it ends the run\ng.onUpdate(() => {\n  if (g.state !== \"playing\" || plane.z < finishPos[2]) return\n  const off = Math.hypot(plane.x - finishPos[0], plane.y - finishPos[1])\n  if (off < 18) g.win(\"Canyon cleared! \" + g.score + \" / 
... (97 more characters)

<details><summary>result</summary>

```text
edited games/canyon.js: replaced 1 occurrence (first at line 79). Next: check.
```

</details>

`playset.playtest` {"path": "games/canyon.js"}

<details><summary>result</summary>

```text
canyon.js: beatable: novice 8/8, good 8/8, expert 8/8; fastest win 37.4 s (0 errors, 1 warning)
  ran      28 runs (flyer bot) in 20.7 s, 1206 s of play, 58x real time
  goal     Fly through the golden rings down the red canyon and reach the green finish ring
  player   speed 14.0 m/s
  wins     novice 8/8 (38 s), good 8/8 (38 s), expert 8/8 (37 s)
  warning  too_easy: every run won, novice included (8/8, median 38 s), and no run took damage or lost: nothing threatens the player
           fix: add a hazard, an enemy, a timer or a harder jump on the way to the goal; sweep a g.tune value to find where novice drops to ~70 %
  sweep    tune rings (novice/expert wins): 6 -> 100/100 %, 9.5 -> 100/100 %, 12 -> 100/100 %, 13 -> 100/100 %, 16.5 -> 100/100 %, 20 -> 100/100 %
  sweep    tune spacing (novice/expert wins): 25 -> 100/100 %, 33.8 -> 100/100 %, 38 -> 100/100 %, 42.5 -> 100/100 %, 51.2 -> 100/100 %, 60 -> 100/100 %
  sweep    tune sway (novice/expert wins): 4 -> 100/100 %, 10 -> 100/100 %, 16 -> 100/100 %, 22 -> 100/100 %, 28 -> 100/100 %
```

</details>

`playset.edit_file` {"path": "games/canyon.js", "old_text": "// an arch at the start", "new_text": "// sandstone spires rising from the canyon floor between rings: clip one and you lose a life\nconst spireOffset = g.tune(\"spireOffset\", 7, { min: 3, max: 14 })\nfor (let i = 1; i < ringCount; i++) {\n  const a = path(i - 1), b = path(i)\n  const mid = [(a[0] + b[0]) / 2, 0, (a[2] + b[2]) / 2]\n  const side = i % 2 ? 
... (214 more characters)

<details><summary>result</summary>

```text
edited games/canyon.js: replaced 1 occurrence (first at line 58). Next: check.
```

</details>

`playset.edit_file` {"path": "games/canyon.js", "old_text": "  if (off < 18) g.win(", "new_text": "  const need = Math.ceil(ringCount * 0.75)\n  if (off < 18 && g.score < need) g.lose(\"Only \" + g.score + \" rings, you needed \" + need)\n  else if (off < 18) g.win("}

<details><summary>result</summary>

```text
edited games/canyon.js: replaced 1 occurrence (first at line 96). Next: check.
```

</details>

`playset.edit_file` {"path": "games/canyon.js", "old_text": "  goal: \"Fly through the golden rings down the red canyon and reach the green finish ring\",", "new_text": "  goal: \"Fly through at least 3 of every 4 golden rings, dodge the rock spires, and cross the green finish ring\","}

<details><summary>result</summary>

```text
edited games/canyon.js: replaced 1 occurrence (first at line 1). Next: check.
```

</details>

`playset.playtest` {"path": "games/canyon.js"}

<details><summary>result</summary>

```text
canyon.js: beatable: novice 8/8, good 8/8, expert 8/8; fastest win 37.6 s (0 errors, 1 warning)
  ran      28 runs (flyer bot) in 24.3 s, 1212 s of play, 50x real time
  goal     Fly through at least 3 of every 4 golden rings, dodge the rock spires, and cross the green finish ring
  player   speed 14.0 m/s
  wins     novice 8/8 (38 s), good 8/8 (38 s), expert 8/8 (38 s)
  warning  too_easy: every run won, novice included (8/8, median 38 s), and no run took damage or lost: nothing threatens the player
           fix: add a hazard, an enemy, a timer or a harder jump on the way to the goal; sweep a g.tune value to find where novice drops to ~70 %; or g.tune("rings", 13) (line 15): measured novice 75 %, expert 100 % at that value
  sweep    tune rings (novice/expert wins): 6 -> 100/100 %, 9.5 -> 100/100 %, 12 -> 100/100 %, 13 -> 75/100 %, 16.5 -> 100/100 %, 20 -> 100/100 %
  sweep    tune spacing (novice/expert wins): 25 -> 100/100 %, 33.8 -> 100/100 %, 38 -> 100/100 %, 42.5 -> 100/100 %, 51.2 -> 100/100 %, 60 -> 100/100 %
  sweep    tune sway (novice/expert wins): 4 -> 100/100 %, 10 -> 100/100 %, 16 -> 100/100 %, 22 -> 100/100 %, 28 -> 100/100 %
```

</details>

**Claude:** The game builds and the bots beat it every time. I'm making it harder (rock spires closer to the flight line, tighter timer) and testing again.

`playset.playtest` {"path": "games/canyon.js", "set": {"spireOffset": 2, "time": 50, "sway": 24}, "runs": 8}

<details><summary>result</summary>

```text
canyon.js: beatable: novice 2/8, good 3/8, expert 6/8; fastest win 40.7 s (0 errors, 0 warnings)
  ran      28 runs (flyer bot) in 2.4 s, 1311 s of play, 535x real time
  goal     Fly through at least 3 of every 4 golden rings, dodge the rock spires, and cross the green finish ring
  player   speed 14.0 m/s
  wins     novice 2/8 (43 s), good 3/8 (42 s), expert 6/8 (41 s)
```

</details>

`playset.playtest` {"path": "games/canyon.js", "set": {"spireOffset": 3, "time": 60, "sway": 22}}

<details><summary>result</summary>

```text
canyon.js: beatable: novice 5/8, good 4/8, expert 8/8; fastest win 39.6 s (0 errors, 0 warnings)
  ran      28 runs (flyer bot) in 2.6 s, 1356 s of play, 524x real time
  goal     Fly through at least 3 of every 4 golden rings, dodge the rock spires, and cross the green finish ring
  player   speed 14.0 m/s
  wins     novice 5/8 (42 s), good 4/8 (41 s), expert 8/8 (40 s)
```

</details>

**Claude:** Good balance. Applying those values.

`playset.edit_file` {"path": "games/canyon.js", "old_text": "const sway = g.tune(\"sway\", 16, { min: 4, max: 28 })\nconst timeLimit = g.tune(\"time\", 75,", "new_text": "const sway = g.tune(\"sway\", 22, { min: 4, max: 28 })\nconst timeLimit = g.tune(\"time\", 60,"}

<details><summary>result</summary>

```text
edited games/canyon.js: replaced 1 occurrence (first at line 16). Next: check.
```

</details>

`playset.edit_file` {"path": "games/canyon.js", "old_text": "g.tune(\"spireOffset\", 7,", "new_text": "g.tune(\"spireOffset\", 3,"}

<details><summary>result</summary>

```text
edited games/canyon.js: replaced 1 occurrence (first at line 60). Next: check.
```

</details>

`playset.playtest` {"path": "games/canyon.js", "fixes": false}

<details><summary>result</summary>

```text
canyon.js: beatable: novice 5/8, good 4/8, expert 8/8; fastest win 39.6 s (0 errors, 0 warnings)
  ran      28 runs (flyer bot) in 2.6 s, 1356 s of play, 518x real time
  goal     Fly through at least 3 of every 4 golden rings, dodge the rock spires, and cross the green finish ring
  player   speed 14.0 m/s
  wins     novice 5/8 (42 s), good 4/8 (41 s), expert 8/8 (40 s)
```

</details>

`playset.check` {"path": "games/canyon.js"}

`playset.clip` {"path": "games/canyon.js", "seconds": 8, "start": 4}

<details><summary>result</summary>

```text
canyon.js: ok (0 warnings); next: playtest for win rates and difficulty
  ran      3 runs (flyer bot) in 4.4 s, 18 s of play
  goal     Fly through at least 3 of every 4 golden rings, dodge the rock spires, and cross the green finish ring
  player   speed 14.0 m/s

[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-canyon-flyer/651d6494-e8ce-4c68-9295-d37a10d8a595/tool-results/mcp-playset-blob-1798043898532-57rtw8.png]
```

</details>

<details><summary>result</summary>

```text
files: games/.playset/canyon-clip.gif, games/.playset/canyon-clip-sheet.png
games/.playset/canyon-clip.gif 8.0 s from 4.0 s, 640x360 at 15 fps, 2949 KB; kept under 3 MB: every second frame kept (7.5 fps), scaled to 559x315; bot flyer; on average 35 % of pixels change per frame, 0 of 119 frames identical to the previous one; game playing score 3
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-canyon-flyer/651d6494-e8ce-4c68-9295-d37a10d8a595/tool-results/mcp-playset-blob-1798043903533-g4birn.png]
```

</details>

**Claude:** Looks right: sunset sky, red mesas, glowing rings and spires to dodge. Exporting.

`playset.export_web` {"path": "games/canyon.js", "out": "dist/canyon-ringrunner.html", "title": "Canyon Ringrunner"}

<details><summary>result</summary>

```text
wrote dist/canyon-ringrunner.html (3.24 MB, engine 2.29 MB packed); open it in a browser or put it on any static host
```

</details>

**Claude:** I made **Canyon Ringrunner** and exported it as a web page.

**Play it:** open `dist/canyon-ringrunner.html` in a browser. It's one file and runs straight from disk. The game's source is `games/canyon.js`.

**What's in it**
- You fly a small yellow plane down a winding red-rock canyon at sunset. Striped mesas line both sides, and you fly under a big sandstone arch at the start.
- There are 12 glowing gold rings along the route. Each one you pass turns orange, plays a chime that rises in pitch, and adds to your ring count.
- Tall rock spires stand between the rings near the flight line. Hitting one costs a life, and you have 3.
- You have a 60-second timer. To win, fly through at least 9 of the 12 rings and then cross the green finish ring. If you finish with too few rings, or fly wide past the finish, you lose.
- **Controls:** W/S climb and dive, A/D steer, Space to boost, Shift to slow down.

**Testing:** the check runs with no errors or warnings. In the last batch of bot test runs (8 per skill level), beginner bots won 5 of 8, mid-level bots 4 of 8 and expert bots 8 of 8. A typical win takes about 40 seconds. I also watched a recorded clip and it looks as intended: sunset sky, red mesas, glowing rings and spires to fly around.

The ring count, ring spacing, how much the canyon winds, the time limit and how close the spires sit to the route are named settings near the top of `games/canyon.js`. If you change any of them, run the export again to update the web page.

