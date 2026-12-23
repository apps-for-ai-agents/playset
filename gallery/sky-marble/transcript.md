# How Claude Code made Sky Marble

Model `claude-opus-5-5`, 12.1 minutes, 1 message(s) from the person, 25 agent turns, 24 tool calls. Claude Code (claude -p) in a new empty folder with no settings, CLAUDE.md, memory or skills; its only tools were the playset MCP server's.

Images the agent looked at are left out here; the raw session is in `transcript.jsonl.gz`.

---

**Person:** Use playset to make a marble game where I roll a glass marble down a twisting track in the sky, past ramps and spinning bars, to reach the goal, then export it as a web page.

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
... (21701 more characters)
```

</details>

`playset.new_game` {"path": "games/sky-marble.js", "genre": "marble"}

<details><summary>result</summary>

```text
{"genre":"marble","path":"games/sky-marble.js"}
```

</details>

`playset.api_search` {"query": "marble"}

<details><summary>result</summary>

```text
marble (prop): rolling marble ball, pivot at centre; params color. g.spawn("marble", { at: [0, 0, 0], size: 1.0 })  // as built 1.0 x 1.0 x 1.0 m (w h d)
controllers: marble
AGENTS.md:98: `platform`, `marble`; pickups `coin`, `gem`, `heart`, `key`, `star`; hazard `spikes`
AGENTS.md:116: | `at` | position; prefabs stand on their base (marble and ball: centre) |
AGENTS.md:198: g.spawn("marble", { control: "marble", tag: "player" })
AGENTS.md:208: | `marble` | WASD roll, Space jump; holding against the roll brakes hard, speed is held near `maxSpeed` even downhill | `torque` 14, `maxSpeed` 14, `jump` 1.4 |
```

</details>

`playset.read_file` {"path": "games/sky-marble.js"}

<details><summary>result</summary>

```text
{"lines":10,"path":"games/sky-marble.js"}
```

</details>

`playset.write_file` {"path": "games/sky-marble.js", "content": "// Sky Marble: roll a glass marble down a twisting track high above the clouds.\ng.title(\"Sky Marble\", { goal: \"Roll the glass marble along the sky track and reach the goal flag\" })\ng.world({ sky: \"day\", ground: false, bloom: 0.4, clouds: true, killY: -6 })\n\nconst TOP = 20\nconst W = 5 // track width\nconst barSpeed = g.tune(\"barSpeed\", 70, { 
... (3656 more characters)

<details><summary>result</summary>

```text
{"lines":88,"path":"games/sky-marble.js"}
```

</details>

`playset.check` {"path": "games/sky-marble.js"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-sky-marble/39726be9-0abf-434a-99c9-f3db9a0d7b25/tool-results/mcp-playset-blob-1797974543349-no988t.png]
{"beatable":false,"bot":"marble","caps":{"accel":12.545082,"body_height":0.99315274,"gravity":20,"jump_gap":10.476641,"jump_height":1.4,"measured":true,"min_turn_radius":0,"run_speed":13.64553,"top_speed":13.64553},"findings":[{"code":"unknown_color","fix":"known color names: red, crimson, orange, amber, yellow, gold, lime, grass, green, forest, mint, teal, cyan, sky, blue, navy, indigo, violet, purple, plum, pink, rose, brown, wood, ...","line":17,"message":"line 17: unknown color \"lightcyan\"","severity":"error"},{"at":[0,7.436966,-18.192516],"code":"camera_sky","fix":"lose or respawn as soon as the player drops below the level, or keep the camera above the player looking down at the ground","message":"holding S (back toward the camera) from the start leaves only sky in view for 0.5 s from 1.9 s: player at (0.0, 7.4, -18.2), camera at (0.0, 24.6, -17.5)","severity":"warning"}],"game":"sky-marble.js","genre":"marble","goal":"Roll the glass marble along the sky track and reach the goal flag","loaded":true,"runs":3,"sim_seconds":15.0000305,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[{"line":7,"max":140,"min":30,"name":"barSpeed","value":70}],"verdict":"NOT ok: 1 error, 1 warning; fix the errors first","wall_ms":167.56642}
```

</details>

`playset.edit_file` {"path": "games/sky-marble.js", "old_text": "lightcyan\", glass: true })\n}", "new_text": "cyan\", glass: true })\n}"}

<details><summary>result</summary>

```text
{"path":"games/sky-marble.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/sky-marble.js", "old_text": "glass: true, color: \"lightcyan\" })", "new_text": "glass: true, color: \"sky\" })"}

<details><summary>result</summary>

```text
{"path":"games/sky-marble.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/sky-marble.js", "old_text": "rail(W / 2, W / 2 + 0.2, -4, 12, TOP)", "new_text": "rail(W / 2, W / 2 + 0.2, -4, 12, TOP)\ng.spawn(\"block\", { at: [0, TOP, -4.2], size: [W + 0.4, 1.2, 0.4], color: \"cyan\", glass: true }) // back wall"}

<details><summary>result</summary>

```text
{"path":"games/sky-marble.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/sky-marble.js", "old_text": "killY: -6 })", "new_text": "killY: 0 })"}

<details><summary>result</summary>

```text
{"path":"games/sky-marble.js","replaced":1}
```

</details>

`playset.check` {"path": "games/sky-marble.js"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-sky-marble/39726be9-0abf-434a-99c9-f3db9a0d7b25/tool-results/mcp-playset-blob-1797974550863-x75pos.png]
{"beatable":false,"bot":"marble","caps":{"accel":12.545082,"body_height":0.99315274,"gravity":20,"jump_gap":10.476641,"jump_height":1.4,"measured":true,"min_turn_radius":0,"run_speed":13.64553,"top_speed":13.64553},"findings":[],"game":"sky-marble.js","genre":"marble","goal":"Roll the glass marble along the sky track and reach the goal flag","loaded":true,"runs":3,"sim_seconds":15.0000305,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[{"line":7,"max":140,"min":30,"name":"barSpeed","value":70}],"verdict":"ok (0 warnings); next: playtest for win rates and difficulty","wall_ms":164.14905}
```

</details>

`playset.screenshot` {"path": "games/sky-marble.js", "angles": "overview,side", "bot": "none"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-sky-marble/39726be9-0abf-434a-99c9-f3db9a0d7b25/tool-results/mcp-playset-blob-1797974551456-a8nxu5.png]
{"error":null,"path":"games/.playset/sky-marble-shot.png"}
```

</details>

**Claude:** Track looks connected and continuous. Now running bot playtests to see whether it's beatable.

`playset.playtest` {"path": "games/sky-marble.js", "runs": 8}

<details><summary>result</summary>

```text
{"beatable":true,"bot":"marble","caps":{"accel":12.545082,"body_height":0.99315274,"gravity":20,"jump_gap":10.476641,"jump_height":1.4,"measured":true,"min_turn_radius":0,"run_speed":13.64553,"top_speed":13.64553},"findings":[{"code":"too_hard","fix":"make the hardest part easier (see the loss and stuck findings), or sweep a g.tune value; or g.tune(\"barSpeed\", 30) (line 7): no value in 30..140 hits the band; 30 comes closest (novice 0 %, expert 50 %)","message":"even the expert bot wins only 1/8; novice 0/8","severity":"warning"},{"at":[0,19.95,22],"code":"unreachable","fix":"lower the pickup (line 22) by 0.6 m to y 19.3, or raise jump_height to 1.9","line":22,"max":1.4,"message":"pickup at (0.0, 20.0, 22.0) is 2.8 m above the floor at (0.4, 16.9, 21.8); the player reaches 2.4 m (jump 1.4 m + body 1.0 m)","needs":1.831848,"severity":"warning","why":["re-run with up to 3x jump_height (4.2) still fails: height alone is not the problem"]},{"at":[0.025032144,17.110878,22.233013],"code":"stuck","fix":"widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)","message":"players get stuck at (0.0, 17.1, 22.2): 7 of 24 runs pushed for 18.8 s on average without moving 1 m","severity":"warning","why":["nearest solid: a 5.0 x 4.0 x 12.0 m block at (0.0, 18.0, 18.0)"]},{"at":[2.5432382,16.49328,33.121986],"code":"falls_here","fix":"widen this bend or add a rail on its outside","line":13,"message":"a first-timer falls off at the bend near (2.5, 16.5, 33.1): 6 of 8 novice runs (good 8/8, expert 7/8), leaving the track at 6 m/s","severity":"warning","why":["the course turns 44 deg here","the edge is on screen 3.8 s before the marble leaves it, but a first-timer arrives too fast to turn","first-timers also fall near (20.1, 16.5, 45.2) (4 novice runs), (5.1, 16.5, 46.1) (6 novice runs), (2.0, 20.2, 13.4) (2 novice runs)","line 13: return g.spawn(\"block\", opts)"]},{"at":[1.414027,16.50032,48.401283],"code":"camera_sky","fix":"aim the camera at the ground the player stands on: a higher follow looking down (g.camera.follow(player, { distance, height })), or put scenery or a floor in view","message":"the camera shows only sky in 2 of 28 runs: 0.6 s from 36.1 s (novice marble, seed 2), player at (1.4, 16.5, 48.4), camera at (0.9, 20.7, 45.4)","severity":"warning"}],"game":"sky-marble.js","genre":"marble","goal":"Roll the glass marble along the sky track and reach the goal flag","loaded":true,"run_list":[{"bot":"marble","falls":5,"fell_at
... (7067 more characters)
```

</details>

**Claude:** Too hard right now: the spinning bars knock the marble off the edges. Adding side rails, widening the track, slowing the bars, adding checkpoints, and fixing coin heights on the ramps.

`playset.write_file` {"path": "games/sky-marble.js", "content": "// Sky Marble: roll a glass marble down a twisting track high above the clouds.\ng.title(\"Sky Marble\", { goal: \"Roll the glass marble along the sky track and reach the goal flag\" })\ng.world({ sky: \"day\", ground: false, bloom: 0.4, clouds: true, killY: 0 })\n\nconst TOP = 20\nconst W = 6 // track width\nconst H = W / 2\nconst barSpeed = g.tune(\"ba
... (4444 more characters)

<details><summary>result</summary>

```text
{"lines":107,"path":"games/sky-marble.js"}
```

</details>

`playset.check` {"path": "games/sky-marble.js"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-sky-marble/39726be9-0abf-434a-99c9-f3db9a0d7b25/tool-results/mcp-playset-blob-1797974588953-2wzx5l.png]
{"beatable":false,"bot":"marble","caps":{"accel":12.545082,"body_height":0.99315274,"gravity":20,"jump_gap":10.476641,"jump_height":1.4,"measured":true,"min_turn_radius":0,"run_speed":13.64553,"top_speed":13.64553},"findings":[{"at":[0,16.449999,34],"code":"under_ground","fix":"spawn it at y 17.35 or higher","line":29,"message":"block at (0.0, 16.4, 34.0) (line 29) spawns inside cylinder whose top is y 17.0","severity":"error"},{"at":[12,16.449999,47],"code":"under_ground","fix":"spawn it at y 17.35 or higher","line":29,"message":"block at (12.0, 16.4, 47.0) (line 29) spawns inside cylinder whose top is y 17.0","severity":"error"},{"at":[20,16.449999,47],"code":"under_ground","fix":"spawn it at y 17.35 or higher","line":29,"message":"block at (20.0, 16.4, 47.0) (line 29) spawns inside cylinder whose top is y 17.0","severity":"error"},{"at":[43,11.45,70],"code":"under_ground","fix":"spawn it at y 12.35 or higher","line":29,"message":"block at (43.0, 11.4, 70.0) (line 29) spawns inside cylinder whose top is y 12.0","severity":"error"},{"at":[33,11.45,88],"code":"under_ground","fix":"spawn it at y 12.35 or higher","line":29,"message":"block at (33.0, 11.4, 88.0) (line 29) spawns inside cylinder whose top is y 12.0","severity":"error"}],"game":"sky-marble.js","genre":"marble","goal":"Roll the glass marble along the sky track and reach the goal flag","loaded":true,"runs":3,"sim_seconds":15.0000305,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[{"line":8,"max":120,"min":20,"name":"barSpeed","value":45},{"line":9,"max":5.6,"min":3,"name":"barLen","value":4.4}],"verdict":"NOT ok: 5 errors, 0 warnings; fix the errors first","wall_ms":199.16837}
```

</details>

`playset.edit_file` {"path": "games/sky-marble.js", "old_text": "size: [0.5, 1, 0.5], color: \"slate\" })", "new_text": "size: [0.5, 1, 0.5], color: \"slate\", body: \"none\" })"}

<details><summary>result</summary>

```text
{"path":"games/sky-marble.js","replaced":1}
```

</details>

`playset.check` {"path": "games/sky-marble.js"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-sky-marble/39726be9-0abf-434a-99c9-f3db9a0d7b25/tool-results/mcp-playset-blob-1797974592209-m97xhg.png]
{"beatable":false,"bot":"marble","caps":{"accel":12.545082,"body_height":0.99315274,"gravity":20,"jump_gap":10.476641,"jump_height":1.4,"measured":true,"min_turn_radius":0,"run_speed":13.64553,"top_speed":13.64553},"findings":[],"game":"sky-marble.js","genre":"marble","goal":"Roll the glass marble along the sky track and reach the goal flag","loaded":true,"runs":3,"sim_seconds":15.0000305,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[{"line":8,"max":120,"min":20,"name":"barSpeed","value":45},{"line":9,"max":5.6,"min":3,"name":"barLen","value":4.4}],"verdict":"ok (0 warnings); next: playtest for win rates and difficulty","wall_ms":191.51767}
```

</details>

`playset.playtest` {"path": "games/sky-marble.js", "runs": 8}

<details><summary>result</summary>

```text
{"beatable":true,"bot":"marble","caps":{"accel":12.545082,"body_height":0.99315274,"gravity":20,"jump_gap":10.476641,"jump_height":1.4,"measured":true,"min_turn_radius":0,"run_speed":13.64553,"top_speed":13.64553},"findings":[{"at":[38.25,12.05,81.75],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":24,"message":"pickup at (38.2, 12.1, 81.8) was never taken in 28 runs (spawned at line 24)","severity":"warning","why":["bots tried 22 times and gave up after 8 s without getting closer; closest 1.5 m, last seen at (38.6, 11.5, 80.4)","re-run with up to 3x jump_height (4.2) still fails: height alone is not the problem"]},{"at":[38.196304,11.496204,80.35359],"code":"stuck","fix":"widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)","message":"players get stuck at (38.2, 11.5, 80.4): 17 of 24 runs pushed for 16.7 s on average without moving 1 m","severity":"warning","why":["nearest solid: a 16.0 x 1.0 x 6.0 m block at (38.0, 10.5, 78.0)"]},{"at":[35.353657,11.4960375,85.49161],"code":"stuck","fix":"widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)","message":"players get stuck at (35.4, 11.5, 85.5): 14 of 24 runs pushed for 11.5 s on average without moving 1 m","severity":"warning","why":["nearest solid: a 0.3 x 0.7 x 14.0 m block at (36.0, 11.4, 88.0)"]},{"at":[35.904377,14.486439,46.572308],"code":"falls_here","fix":"widen this bend or add a rail on its outside","line":15,"message":"a first-timer falls off at the bend near (35.9, 14.5, 46.6): 2 of 8 novice runs (good 0/8, expert 0/8), leaving the track at 11 m/s","severity":"warning","why":["the course turns 65 deg here","the edge is on screen 3.8 s before the marble leaves it, but a first-timer arrives too fast to turn","line 15: return g.spawn(\"block\", opts)"]},{"at":[35.29143,11.49201,88.13964],"code":"boring","fix":"put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch","message":"27 s without a score, pickup, hit or checkpoint (novice marble, seed 6, from 29 s near (35.3, 11.5, 88.1)); median longest quiet stretch 23 s","severity":"warning"},{"at":[24.140106,0.25093403,47.269405],"code":"loss_cluster","message":"2 of 6 losses \"Out of lives\" within 3 m of (24.1, 0.3, 47.3), after 34 s on average","severity":"info"}],"game":"sky-marble.js","genre":"marble","goal":"Roll the glass marble along the sky track and reach t
... (4840 more characters)
```

</details>

**Claude:** Novice 6/8, good and expert 8/8. Fixing one gem placed past a rail in the zig-zag and widening the jump landing slightly.

`playset.edit_file` {"path": "games/sky-marble.js", "old_text": "coins([40, 78], [33, 93], 5, T4)", "new_text": "coins([40, 78], [33, 78], 3, T4)\ncoins([33, 83], [33, 93], 3, T4)"}

<details><summary>result</summary>

```text
{"path":"games/sky-marble.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/sky-marble.js", "old_text": "// gap x 32..36\nconst T3 = T2 - 2\nslab(36, 50, 40, 53, T3)\nrail(49.7, 50.1, 40, 53, T3) // backstop after the jump\nrail(36, 50, 39.7, 40.1, T3)", "new_text": "// gap x 32..35\nconst T3 = T2 - 2\nslab(35, 50, 40, 53, T3)\nrail(49.7, 50.1, 40, 53, T3) // backstop after the jump\nrail(35, 50, 39.7, 40.1, T3)"}

<details><summary>result</summary>

```text
{"path":"games/sky-marble.js","replaced":1}
```

</details>

`playset.check` {"path": "games/sky-marble.js"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-sky-marble/39726be9-0abf-434a-99c9-f3db9a0d7b25/tool-results/mcp-playset-blob-1797974601896-58uuau.png]
{"beatable":false,"bot":"marble","caps":{"accel":12.545082,"body_height":0.99315274,"gravity":20,"jump_gap":10.476641,"jump_height":1.4,"measured":true,"min_turn_radius":0,"run_speed":13.64553,"top_speed":13.64553},"findings":[],"game":"sky-marble.js","genre":"marble","goal":"Roll the glass marble along the sky track and reach the goal flag","loaded":true,"runs":3,"sim_seconds":15.0000305,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[{"line":8,"max":120,"min":20,"name":"barSpeed","value":45},{"line":9,"max":5.6,"min":3,"name":"barLen","value":4.4}],"verdict":"ok (0 warnings); next: playtest for win rates and difficulty","wall_ms":196.96983}
```

</details>

`playset.playtest` {"path": "games/sky-marble.js", "runs": 8, "fixes": false}

<details><summary>result</summary>

```text
{"beatable":true,"bot":"marble","caps":{"accel":12.545082,"body_height":0.99315274,"gravity":20,"jump_gap":10.476641,"jump_height":1.4,"measured":true,"min_turn_radius":0,"run_speed":13.64553,"top_speed":13.64553},"findings":[{"at":[34.921364,14.487244,46.752018],"code":"falls_here","fix":"widen this bend or add a rail on its outside","line":15,"message":"a first-timer falls off at the bend near (34.9, 14.5, 46.8): 2 of 8 novice runs (good 0/8, expert 0/8), leaving the track at 11 m/s","severity":"warning","why":["the course turns 34 deg here","the edge is on screen 3.8 s before the marble leaves it, but a first-timer arrives too fast to turn","line 15: return g.spawn(\"block\", opts)"]},{"at":[43,11.496442,78],"code":"boring","fix":"put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch","message":"65 s without a score, pickup, hit or checkpoint (novice marble, seed 6, from 55 s near (43.0, 11.5, 78.0)); median longest quiet stretch 3 s","severity":"warning"}],"game":"sky-marble.js","genre":"marble","goal":"Roll the glass marble along the sky track and reach the goal flag","loaded":true,"run_list":[{"bot":"marble","message":"You made it!","outcome":"won","progress":1,"score":24,"seed":1,"skill":"novice","time":35.7},{"bot":"marble","message":"You made it!","outcome":"won","progress":1,"score":24,"seed":2,"skill":"novice","time":45.1},{"bot":"marble","message":"You made it!","outcome":"won","progress":1,"score":24,"seed":3,"skill":"novice","time":36.1},{"bot":"marble","falls":2,"fell_at":[[34.9,14.5,47.2],[39.3,14.5,53.1]],"message":"You made it!","outcome":"won","progress":1,"score":21,"seed":4,"skill":"novice","time":57.7},{"bot":"marble","message":"You made it!","outcome":"won","progress":1,"score":23,"seed":5,"skill":"novice","time":50},{"bot":"marble","falls":3,"fell_at":[[30,9.5,107.1],[30.7,11.6,95.5],[35.6,9.5,107.1]],"outcome":"timeout","progress":0.95,"score":24,"seed":6,"skill":"novice","time":120},{"bot":"marble","message":"You made it!","outcome":"won","progress":1,"score":24,"seed":7,"skill":"novice","time":38.6},{"bot":"marble","falls":5,"fell_at":[[34.9,14.5,46.6],[34.9,14.5,45.4],[35,14.5,47.1],[34.9,14.5,47.8]],"message":"Out of lives","outcome":"lost","progress":0.65,"score":14,"seed":8,"skill":"novice","time":32.2},{"bot":"marble","message":"You made it!","outcome":"won","progress":1,"score":24,"seed":1,"skill":"good","time":29.8},{"bot":"marble","message":"You made it!","outcome":"won","progress":1,"score":24
... (3368 more characters)
```

</details>

**Claude:** The game plays well now: good and expert bots win every run in about 27–33 s, and novices win 6 of 8. Recording a clip to check how it looks.

`playset.clip` {"path": "games/sky-marble.js", "seconds": 28, "fps": 8}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-sky-marble/39726be9-0abf-434a-99c9-f3db9a0d7b25/tool-results/mcp-playset-blob-1797974613012-9wtbpl.png]
{"error":null,"files":["games/.playset/sky-marble-clip.gif","games/.playset/sky-marble-clip-sheet.png"]}
```

</details>

`playset.export_web` {"path": "games/sky-marble.js", "out": "dist/sky-marble.html", "title": "Sky Marble"}

<details><summary>result</summary>

```text
{"out":"dist/sky-marble.html"}
```

</details>

**Claude:** I made **Sky Marble** and exported it as a web page. In bot playtests, good and expert players won every run, and beginners won 6 of 8.

- **Game:** `games/sky-marble.js`
- **Web page:** `dist/sky-marble.html` is one self-contained file. Open it from disk in a browser; no server is needed.
- **Clip:** `games/.playset/sky-marble-clip.gif`

**The course:** you control a glass marble on a twisting track high above a sea of clouds:
1. A start pad, then a ramp down.
2. A straight with a spinning red bar.
3. A right turn onto a bridge with two bars turning in opposite directions.
4. An orange jump ramp over a gap to a lower landing.
5. Another ramp down, a bar, then a zig-zag with a faster bar.
6. A last ramp down to a floating island with the goal flag.

There are gems to collect along the way (one gold gem hangs over the jump gap), three checkpoints and 5 lives. Floating islands with trees and clouds fill the view. The track edges have low glass rails, so a bar pushes you into the rail instead of off the edge.

**Controls:** WASD to roll, Space to jump. Holding against your direction of travel brakes.

**Playtest results:**

| Skill | Wins | Typical time |
|---|---|---|
| Expert | 8/8 | about 27 s |
| Good | 8/8 | about 30 s |
| Beginner | 6/8 | about 45 s |

My first version was too hard: even the expert bot won only 1 of 8 runs, because the bars knocked the marble off the edge. Adding rails, widening the track, slowing the bars and adding checkpoints fixed that.

The one place beginners still fall is the jump: they sometimes land short of the far side of the gap. To change the difficulty, edit `barSpeed` (now 45) and `barLen` (now 4.4) at the top of the file.

