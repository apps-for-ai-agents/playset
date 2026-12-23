# How Claude Code made Fox Sky Hop

Model `claude-opus-5-5`, 1.4 minutes, 1 message(s) from the person, 21 agent turns, 20 tool calls. Claude Code (claude -p) in a new empty folder with no settings, CLAUDE.md, memory or skills; its only tools were the playset MCP server's.

Images the agent looked at are left out here; the raw session is in `transcript.jsonl.gz`.

---

**Person:** Use playset to make a 3D platformer where a little fox hops across floating sky islands collecting gems to reach a flag, then export it as a web page.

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
... (22260 more characters)
```

</details>

`playset.api_search` {"query": "island"}

<details><summary>result</summary>

```text
floating_island (nature): floating island: grass top with an irregular rim, rocky underside tapering to a point, hanging roots; pivot at the centre of the grass rim (top is y=0); params seed, color (grass), earth, rock, radius, depth, decor. g.spawn("floating_island", { at: [0, 0, 0], size: 7.3 })  // as built 5.2 x 6.3 x 7.3 m (w h d)
kit island:
palm (nature): palm tree with curved trunk; params seed, color, height. g.spawn("palm", { at: [0, 0, 0], size: 4.8 })  // as built 4.2 x 4.8 x 4.6 m (w h d), at is the base
platform (prop): grass-topped floating platform, top at y=height; params size [w,h,d], color, style grass|stone|wood|ice. g.spawn("platform", { at: [0, 0, 0], size: 4.1 })  // as built 4.1 x 1.0 x 4.1 m (w h d)
rock (nature): rounded rock; params seed, color, moss. g.spawn("rock", { at: [0, 0, 0], size: 1.6 })  // as built 1.6 x 0.8 x 1.4 m (w h d), at is the base
bush (nature): round bush; params seed, color, berries. g.spawn("bush", { at: [0, 0, 0], size: 1.7 })  // as built 1.7 x 1.2 x 1.7 m (w h d), at is the base
grass (nature): grass tuft (sways in wind); params seed, color. g.spawn("grass", { at: [0, 0, 0], size: 0.7 })  // as built 0.7 x 0.5 x 0.6 m (w h d), at is the base
flowers (nature): small flower patch; params seed, color. g.spawn("flowers", { at: [0, 0, 0], size: 0.6 })  // as built 0.6 x 0.5 x 0.5 m (w h d), at is the base
cloud (nature): puffy cloud; params seed, color. g.spawn("cloud", { at: [0, 0, 0], size: 4.4 })  // as built 4.4 x 1.3 x 1.9 m (w h d), at is the base
boat (vehicle): small motor boat; params color. g.spawn("boat", { at: [0, 0, 0], size: 4.1 })  // as built 2.0 x 1.9 x 4.1 m (w h d), at is the base
water (primitive): water surface (renderer animates it); params size [x,_,z], cells, color. g.spawn("water", { at: [0, 0, 0], size: 40.0 })  // as built 40.0 x 0.0 x 40.0 m (w h d), at is the base
coin (pickup): spinning gold coin; params color. g.spawn("coin", { at: [0, 0, 0], size: 0.6 })  // as built 0.6 x 0.6 x 0.1 m (w h d), it floats 0.1 m above at
gem (pickup): faceted gem; params color. g.spawn("gem", { at: [0, 0, 0], size: 0.6 })  // as built 0.6 x 0.5 x 0.6 m (w h d), it floats 0.1 m above at
sky golden: the default: low warm sun, long shadows, golden light. g.world({ sky: "golden" })
sky day: clear blue sky, high white sun, light haze. g.world({ sky: "day" })
sky sunset: orange horizon under a violet-blue sky, low sun from the side. g.world({ sky: "sunset" })
music upbeat: bright major-key pop loop, 124
... (1383 more characters)
```

</details>

`playset.api_search` {"query": "fox"}

<details><summary>result</summary>

```text
fox (character): chibi fox hero with bushy white-tipped tail (Biped); params color (fur), belly. g.spawn("fox", { at: [0, 0, 0], size: 1.5 })  // as built 0.8 x 1.5 x 1.1 m (w h d), at is the base
AGENTS.md:102: - animals `fox`, `cat`, `dog`, `bunny`, `frog`, `bear`, `penguin`, `duck`, `pig`, `panda`,
```

</details>

`playset.write_file` {"path": "games/fox_islands.js", "content": "// Fox Sky Hop: a little fox hops across floating sky islands collecting gems, then reaches the flag.\ng.title(\"Fox Sky Hop\", { goal: \"Collect every gem across the sky islands, then reach the flag\" })\ng.world({ sky: \"golden\", ground: false, fog: 0.3, bloom: 0.4 })\n\nconst gap = g.tune(\"gap\", 1.0, { min: 0.6, max: 1.4 })   // scales distances b
... (2743 more characters)

<details><summary>result</summary>

```text
wrote games/fox_islands.js (68 lines). Next: check.
```

</details>

`playset.check` {"path": "games/fox_islands.js"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-fox-islands/bef99b24-8488-44d2-9b55-4231faafc21f/tool-results/mcp-playset-blob-1798011117248-e7tndf.png]
{"beatable":false,"bot":"platformer","caps":{"accel":46.312496,"body_height":1.5057502,"gravity":20,"jump_gap":4.708191,"jump_height":2.4944525,"measured":true,"min_turn_radius":0,"run_speed":6.5,"top_speed":6.5},"findings":[{"code":"unknown_color","fix":"known color names: red, crimson, orange, amber, yellow, gold, lime, grass, green, forest, mint, teal, cyan, sky, blue, navy, indigo, violet, purple, plum, pink, rose, brown, wood, ...","line":40,"message":"line 40: unknown color \"hotpink\"","severity":"error"},{"code":"unknown_api","fix":"did you mean g.restart?","line":64,"message":"line 64: g.onStart is not part of the API","severity":"warning"}],"game":"fox_islands.js","genre":"platformer","goal":"Collect every gem across the sky islands, then reach the flag","loaded":true,"runs":3,"sim_seconds":15.0000305,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[{"line":5,"max":1.4,"min":0.6,"name":"gap","value":1}],"verdict":"NOT ok: 1 error, 1 warning; fix the errors first","wall_ms":489.39377}
```

</details>

`playset.edit_file` {"path": "games/fox_islands.js", "old_text": "  [-10, 4.6, 50, 3],\n  [-6, 5.2, 59, 2.6],", "new_text": "  [-9, 4.6, 49, 3],\n  [-5, 5.2, 57, 2.6],"}

<details><summary>result</summary>

```text
edited games/fox_islands.js: replaced 1 occurrence (first at line 17). Next: check.
```

</details>

`playset.edit_file` {"path": "games/fox_islands.js", "old_text": "[\"deepskyblue\", \"magenta\", \"lime\", \"gold\", \"orangered\"]", "new_text": "[\"sky\", \"purple\", \"lime\", \"gold\", \"orange\"]"}

<details><summary>result</summary>

```text
edited games/fox_islands.js: replaced 1 occurrence (first at line 22). Next: check.
```

</details>

`playset.edit_file` {"path": "games/fox_islands.js", "old_text": "color: \"hotpink\", value: 3 })", "new_text": "color: \"pink\", value: 3 })"}

<details><summary>result</summary>

```text
edited games/fox_islands.js: replaced 1 occurrence (first at line 40). Next: check.
```

</details>

`playset.edit_file` {"path": "games/fox_islands.js", "old_text": "g.onStart(() => g.banner(\"Hop to the flag!\", 2))", "new_text": "g.after(0.3, () => g.banner(\"Hop to the flag!\", 2))"}

<details><summary>result</summary>

```text
edited games/fox_islands.js: replaced 1 occurrence (first at line 63). Next: check.
```

</details>

**Claude:** Also fixing the stale comment and other possibly-unknown colours ("violet", "cyan" are listed). Running check:

`playset.edit_file` {"path": "games/fox_islands.js", "old_text": "// Moving cloud platform between island 7 and 8 isn't needed; add a drifting platform as a shortcut bonus", "new_text": "// A drifting wooden platform carries the fox out to a bonus gem"}

<details><summary>result</summary>

```text
edited games/fox_islands.js: replaced 1 occurrence (first at line 36). Next: check.
```

</details>

`playset.check` {"path": "games/fox_islands.js"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-fox-islands/bef99b24-8488-44d2-9b55-4231faafc21f/tool-results/mcp-playset-blob-1798011131189-to9ddl.png]
{"beatable":false,"bot":"platformer","caps":{"accel":46.312496,"body_height":1.5057502,"gravity":20,"jump_gap":4.708191,"jump_height":2.4944525,"measured":true,"min_turn_radius":0,"run_speed":6.5,"top_speed":6.5},"findings":[],"game":"fox_islands.js","genre":"platformer","goal":"Collect every gem across the sky islands, then reach the flag","loaded":true,"runs":3,"sim_seconds":15.0000305,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[{"line":5,"max":1.4,"min":0.6,"name":"gap","value":1}],"verdict":"ok (0 warnings); next: playtest for win rates and difficulty","wall_ms":471.9941}
```

</details>

`playset.playtest` {"path": "games/fox_islands.js"}

<details><summary>result</summary>

```text
fox_islands.js: NOT beatable: unbeatable: no bot won in 24 runs; best progress 55 % (good platformer, seed 8) at (12.1, -0.4, 28.6) (1 error, 7 warnings)
  ran      28 runs (platformer bot) in 2.3 s, 409 s of play, 176x real time
  goal     Collect every gem across the sky islands, then reach the flag
  player   jump 2.5 m, gap 4.7 m, run 6.5 m/s, reach 4.0 m above a floor
  wins     novice 0/8 (best 54 %), good 0/8 (best 55 %), expert 0/8 (best 54 %)
  error    unbeatable: no bot won in 24 runs; best progress 55 % (good platformer, seed 8) at (12.1, -0.4, 28.6)
           why: 24 of 24 runs lost: "Out of lives" (24x)
           why: re-run with up to 3x jump_height (7.5) still fails: height alone is not the problem
  warning  never_taken: pickup at (4.0, 4.3, 38.0) was never taken in 28 runs (spawned at line 29)
           why: re-run with up to 3x jump_height (7.5) still fails: height alone is not the problem
           fix: check that touching it is handled (onTouch with its tag) and that the path to it is clear
  warning  never_taken: pickup at (-4.0, 5.2, 42.0) was never taken in 28 runs (spawned at line 29)
           why: re-run with up to 3x jump_height (7.5) still fails: height alone is not the problem
           fix: check that touching it is handled (onTouch with its tag) and that the path to it is clear
  warning  never_taken: pickup at (-9.0, 5.8, 49.0) was never taken in 28 runs (spawned at line 29)
           fix: check that touching it is handled (onTouch with its tag) and that the path to it is clear
  warning  never_taken: pickup at (-5.0, 6.3, 57.0) was never taken in 28 runs (spawned at line 29)
           fix: check that touching it is handled (onTouch with its tag) and that the path to it is clear
  warning  unreachable: pickup at (12.0, 4.5, 28.0) floats 1.5 m from the nearest reachable floor at (12.0, 2.7, 29.5) (+1.6 m height); nothing to stand on near it
           fix: put a platform under the pickup (line 35) or move it next to the floor at (12.0, 2.7, 29.5)
  warning  unreachable: pickup at (-16.0, 5.9, 42.0) floats 6.7 m from the nearest reachable floor at (-11.1, 4.7, 46.7) (+1.0 m height); nothing to stand on near it
           fix: put a platform under the pickup (line 40) or move it next to the floor at (-11.1, 4.7, 46.7)
  warning  falls_here: a first-timer misses the jump near (-0.2, 0.6, 4.3): 8 of 8 novice runs (good 8/8, expert 8/8) leave the lip at 5 m/s and drop into the 2.2 m gap
           why: line 26: g.spawn("f
... (382 more characters)
```

</details>

`playset.screenshot` {"path": "games/fox_islands.js", "angles": "top", "at": 0.5, "bot": "none"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-fox-islands/bef99b24-8488-44d2-9b55-4231faafc21f/tool-results/mcp-playset-blob-1798011138694-bromoy.png]
{"error":null,"path":"games/.playset/fox_islands-shot.png"}
```

</details>

`playset.run_steps` {"path": "games/fox_islands.js", "inputs": ".60 W30 WJ20 W40 .30"}

<details><summary>result</summary>

```text
180 frames (3.00 s) of fox_islands.js
state playing score 2 health 3 lives 5

player every 0.5 s:
  0.50 s  player (-0.00, 0.08, 0.00)  speed 0.0 m/s  vy 0.0  grounded
  1.00 s  player (-0.00, 0.08, 0.00)  speed 0.0 m/s  vy 0.0  grounded
  1.50 s  player (-0.00, 0.08, 2.88)  speed 6.5 m/s  vy 0.0  grounded
  2.00 s  player (-0.00, 1.81, 6.13)  speed 6.5 m/s  vy -8.5
  2.50 s  player (-0.00, 0.58, 9.38)  speed 6.5 m/s  vy 0.0  grounded
  3.00 s  player (-0.00, 0.58, 9.59)  speed 0.0 m/s  vy 0.0  grounded

events:
  0.02 s  touch fox#0 floating_island#1 player|
  1.65 s  touch platform#20 gem#21 |pickup
  1.70 s  touch fox#0 #18 player|pickup
  1.70 s  score fox#0 #18 pickup
  2.12 s  touch fox#0 floating_island#2 player|
  2.47 s  touch fox#0 #3 player|pickup
  2.47 s  score fox#0 #3 pickup
```

</details>

`playset.edit_file` {"path": "games/fox_islands.js", "old_text": "// Bonus gems floating over the gaps (collected mid-jump)\ng.spawn(\"gem\", { at: [0, 2.2, 5 * gap], tag: \"pickup\", spin: 120, bob: 0.2, color: \"violet\" })\ng.spawn(\"gem\", { at: [12 * gap, 4.2, 28 * gap], tag: \"pickup\", spin: 120, bob: 0.2, color: \"cyan\" })\n\n// A drifting wooden platform carries the fox out to a bonus gem\nconst mover = g.s
... (1062 more characters)

<details><summary>result</summary>

```text
edited games/fox_islands.js: replaced 1 occurrence (first at line 32). Next: check.
```

</details>

`playset.playtest` {"path": "games/fox_islands.js"}

<details><summary>result</summary>

```text
fox_islands.js: NOT beatable: unbeatable: no bot won in 24 runs; best progress 74 % (novice platformer, seed 8) at (-9.2, 5.4, 48.8) (1 error, 3 warnings)
  ran      28 runs (platformer bot) in 7.9 s, 549 s of play, 70x real time
  goal     Collect every gem across the sky islands, then reach the flag
  player   jump 2.5 m, gap 4.7 m, run 6.5 m/s, reach 4.0 m above a floor
  wins     novice 0/8 (best 74 %), good 0/8 (best 64 %), expert 0/8 (best 64 %)
  error    unbeatable: no bot won in 24 runs; best progress 74 % (novice platformer, seed 8) at (-9.2, 5.4, 48.8)
           why: 2 of 24 runs gave up on the goal near (1.3, 1.3, 12.2)
           why: 24 of 24 runs lost: "Out of lives" (24x)
           why: re-run with jump_height 4.6 (now 2.5): the expert bot succeeds in 1 of 3 runs
           fix: g.tune("gap", 0.8) (line 5): measured novice 50 %, expert 100 % at that value
  warning  never_taken: pickup at (-5.0, 6.3, 57.0) was never taken in 28 runs (spawned at line 29)
           why: re-run with jump_height 4.6 (now 2.5): the expert bot succeeds in 1 of 3 runs
           fix: check that touching it is handled (onTouch with its tag) and that the path to it is clear
  warning  never_taken: pickup at (-16.5, 5.2, 42.0) was never taken in 28 runs (spawned at line 40)
           why: bots tried 1 times and gave up after 8 s without getting closer; closest 2.6 m, last seen at (12.6, 3.4, 33.3)
           why: re-run with jump_height 4.5 (now 2.5): the expert bot succeeds in 2 of 3 runs
           fix: check that touching it is handled (onTouch with its tag) and that the path to it is clear
  warning  falls_here: a first-timer misses the jump near (9.2, 3.4, 33.3): 4 of 8 novice runs (good 8/8, expert 8/8) leave the lip at 3 m/s and drop into the 2.6 m gap
           why: line 26: g.spawn("floating_island", { at: p, params: { radius: r, depth: r * 1.4, seed: i + 3 } })
           fix: shorten the gap or widen the landing, add a catch platform under it, or lengthen the run-up so players arrive faster
  info     loss_cluster: 16 of 28 losses "Out of lives" within 3 m of (3.7, -10.9, 36.8), after 20 s on average
  sweep    tune gap (novice/expert wins): 0.6 -> 75/25 %, 0.8 -> 50/100 %, 1 -> 0/0 %, 1.2 -> 0/0 %, 1.4 -> 0/0 %
```

</details>

`playset.edit_file` {"path": "games/fox_islands.js", "old_text": "g.tune(\"gap\", 1.0,", "new_text": "g.tune(\"gap\", 0.8,"}

<details><summary>result</summary>

```text
edited games/fox_islands.js: replaced 1 occurrence (first at line 5). Next: check.
```

</details>

`playset.playtest` {"path": "games/fox_islands.js"}

<details><summary>result</summary>

```text
fox_islands.js: beatable: novice 6/8, good 8/8, expert 8/8; fastest win 15.6 s (0 errors, 1 warning)
  ran      28 runs (platformer bot) in 0.5 s, 469 s of play, 988x real time
  goal     Collect every gem across the sky islands, then reach the flag
  player   jump 2.5 m, gap 4.7 m, run 6.5 m/s, reach 4.0 m above a floor
  wins     novice 6/8 (19 s), good 8/8 (17 s), expert 8/8 (16 s)
  warning  falls_here: a first-timer misses the jump near (8.6, 3.4, 26.8): 3 of 8 novice runs (good 0/8, expert 0/8) leave the lip at 3 m/s and drop into the 2.0 m gap
           why: line 26: g.spawn("floating_island", { at: p, params: { radius: r, depth: r * 1.4, seed: i + 3 } })
           fix: shorten the gap or widen the landing, add a catch platform under it, or lengthen the run-up so players arrive faster
```

</details>

**Claude:** The game can be won now: the test bots win 6 of 8 times on novice and every time on good and expert. Next I'm recording a short clip to check how it looks, then I'll export it.

`playset.clip` {"path": "games/fox_islands.js", "seconds": 8, "start": 4}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-fox-islands/bef99b24-8488-44d2-9b55-4231faafc21f/tool-results/mcp-playset-blob-1798011171778-go0m6x.png]
{"error":null,"files":["games/.playset/fox_islands-clip.gif","games/.playset/fox_islands-clip-sheet.png"]}
```

</details>

**Claude:** Looks good — fox, islands, gems, ferry and checkpoint all read well. Exporting:

`playset.export_web` {"path": "games/fox_islands.js", "out": "dist/fox_islands.html", "title": "Fox Sky Hop"}

<details><summary>result</summary>

```text
wrote dist/fox_islands.html (3.09 MB, engine 2.19 MB packed); open it in a browser or put it on any static host
```

</details>

**Claude:** I made **Fox Sky Hop** and exported it as a web page.

**Files**
- Game source: `games/fox_islands.js`
- Web page: `dist/fox_islands.html` (3.1 MB, one self-contained file you can open straight from disk or put on any static host)
- Gameplay clip: `games/.playset/fox_islands-clip.gif`

**The game**
- You play a little fox (WASD to move, Space to jump, hold Space to jump higher, Shift to run). The fox hops along 10 floating sky islands that climb upward, with clouds below and a golden sunset sky.
- There are 9 gems. The flag only counts once you've collected all of them.
- One side detour: a moving wooden platform carries you to a small island with a big pink gem worth 3.
- There's a checkpoint halfway, you get 5 lives, falling into the clouds costs a life, and upbeat music plays throughout.
- The distance between islands is a tunable value called `gap`, set to 0.8.

**Testing**
- At first, none of the bots could finish. I had placed two gems floating in mid-air over gaps, which drew the bots into falls, and the islands were too far apart.
- I moved those gems onto islands and set the island spacing to the value the playtest suggested.
- After the changes, bots won 6 of 8 runs on novice and 8 of 8 on both good and expert, in about 16–19 seconds.
- One warning remains: novice players sometimes miss the jump onto the checkpoint island. I left it as the one tricky jump in the level.
- I checked the recorded clip and everything looks right: the fox, islands, gems, moving platform and checkpoint.

One small oddity: the "Gems" counter on screen is really a score, so the pink gem adds 3 and a full run ends at 11, not 9.

