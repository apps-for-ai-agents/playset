# How Claude Code made Fox Islands

Model `claude-opus-5-5`, 7.0 minutes, 1 message(s) from the person, 28 agent turns, 27 tool calls. Claude Code (claude -p) in a new empty folder with no settings, CLAUDE.md, memory or skills; its only tools were the playset MCP server's.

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
... (21701 more characters)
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

`playset.write_file` {"path": "fox_islands.js", "content": "// Fox Islands: a little fox hops across floating sky islands, gathering gems on the way to the flag.\ng.title(\"Fox Islands\", { goal: \"Collect every gem across the sky islands, then reach the flag\" })\ng.world({ sky: \"golden\", ground: false, fog: 0.3, bloom: 0.6 })\n\nconst gap = g.tune(\"gap\", 2.8, { min: 1.5, max: 4.5 })        // edge-to-edge distan
... (2591 more characters)

<details><summary>result</summary>

```text
{"lines":74,"path":"fox_islands.js"}
```

</details>

`playset.check` {"path": "fox_islands.js"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-fox-islands/219e96bb-50f9-4c14-ac18-3a26ad6d15d1/tool-results/mcp-playset-blob-1797972677708-8be6m6.png]
{"beatable":false,"bot":"platformer","caps":{"accel":46.312496,"body_height":1.5057502,"gravity":20,"jump_gap":4.708191,"jump_height":2.4944525,"measured":true,"min_turn_radius":0,"run_speed":6.5,"top_speed":6.5},"findings":[{"code":"unknown_api","fix":"did you mean g.win?","line":71,"message":"line 71: g.onWin is not part of the API","severity":"warning"}],"game":"fox_islands.js","genre":"platformer","goal":"Collect every gem across the sky islands, then reach the flag","loaded":true,"runs":3,"sim_seconds":15.0000305,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[{"line":5,"max":4.5,"min":1.5,"name":"gap","value":2.8},{"line":6,"max":3.5,"min":1.6,"name":"jump","value":2.4}],"verdict":"ok (1 warning); next: playtest for win rates and difficulty","wall_ms":366.07892}
```

</details>

`playset.edit_file` {"path": "fox_islands.js", "old_text": "g.onWin(() => { g.fx(\"confetti\", fox.pos); g.sfx(\"win\") })\n", "new_text": ""}

<details><summary>result</summary>

```text
{"path":"fox_islands.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "fox_islands.js", "old_text": "    g.spawn(\"tree\", { at: [x - r + 1.2, y, z + 0.5], scale: 0.8 })", "new_text": "    g.spawn(\"tree\", { at: [x - r + 1.4, y, z + r - 1.6], scale: 0.8 })"}

<details><summary>result</summary>

```text
{"path":"fox_islands.js","replaced":1}
```

</details>

`playset.playtest` {"path": "fox_islands.js"}

<details><summary>result</summary>

```text
{"beatable":false,"bot":"platformer","caps":{"accel":46.312496,"body_height":1.5057502,"gravity":20,"jump_gap":4.708191,"jump_height":2.4944525,"measured":true,"min_turn_radius":0,"run_speed":6.5,"top_speed":6.5},"findings":[{"at":[0.7391592,-7.8417406,7.8020506],"code":"unbeatable","fix":"lower the floor at (-0.6, 4.9, 75.9) by 2.6 m, or add a step between (-0.6, 0.1, -3.2) and (-0.6, 4.9, 75.9); or raise jump_height to 6279822.0","max":2.4944525,"message":"no bot won in 24 runs; best progress 47 % (novice platformer, seed 3) at (0.7, -7.8, 7.8)","needs":6279822,"severity":"error","why":["goal at (0.4, 6.4, 77.5) sits on a ledge 4.8 m above the nearest reachable floor at (-0.6, 0.1, -3.2); max jump is 2.5 m","24 of 24 runs lost: \"Out of lives\" (24x)","re-run with up to 3x jump_height (7.5) still fails: height alone is not the problem"]},{"at":[-1,1.45,10.5],"code":"unreachable","fix":"move the floor at (-1.4, 0.6, 9.6) 9.1 m closer to (-0.9, 0.1, -3.2) (gap 12.8 m, clear 4.0 m), or add a platform in the middle; or raise jump_height to 6279822.0","line":34,"max":2.4944525,"message":"pickup at (-1.0, 1.5, 10.5): the jump from (-0.9, 0.1, -3.2) to (-1.4, 0.6, 9.6) is a 12.8 m gap and +0.5 m up; the player clears 4.0 m at that height (jump 2.5 m)","needs":6279822,"severity":"warning","why":["re-run with up to 3x jump_height (7.5) still fails: height alone is not the problem"]},{"at":[1,1.45,10.5],"code":"unreachable","fix":"move the floor at (0.1, 0.6, 9.6) 9.1 m closer to (-0.2, 0.1, -3.2) (gap 12.8 m, clear 4.0 m), or add a platform in the middle; or raise jump_height to 6279822.0","line":35,"max":2.4944525,"message":"pickup at (1.0, 1.5, 10.5): the jump from (-0.2, 0.1, -3.2) to (0.1, 0.6, 9.6) is a 12.8 m gap and +0.5 m up; the player clears 4.0 m at that height (jump 2.5 m)","needs":6279822,"severity":"warning","why":["re-run with up to 3x jump_height (7.5) still fails: height alone is not the problem"]},{"at":[2,2.15,19.7],"code":"unreachable","fix":"move the floor at (0.8, 1.3, 18.8) 18.8 m closer to (-0.2, 0.1, -3.2) (gap 22.1 m, clear 3.6 m), or add a platform in the middle; or raise jump_height to 6279822.0","line":34,"max":2.4944525,"message":"pickup at (2.0, 2.2, 19.7): the jump from (-0.2, 0.1, -3.2) to (0.8, 1.3, 18.8) is a 22.1 m gap and +1.2 m up; the player clears 3.6 m at that height (jump 2.5 m)","needs":6279822,"severity":"warning"},{"at":[4,2.15,19.7],"code":"unreachable","fix":"move the floor at (3.2, 1.3, 18.8) 19.0 m closer to (-0.2,
... (9130 more characters)
```

</details>

**Claude:** Quick status: the first playtest showed the islands sit too far apart to jump, so I'm checking their real sizes from above before I respace them.

`playset.screenshot` {"path": "fox_islands.js", "angles": "top", "bot": "none", "at": 0.5}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-fox-islands/219e96bb-50f9-4c14-ac18-3a26ad6d15d1/tool-results/mcp-playset-blob-1797972692346-hzhxwg.png]
{"error":null,"path":".playset/fox_islands-shot.png"}
```

</details>

`playset.run_steps` {"path": "fox_islands.js", "inputs": "W30 WJ25 W40 .30"}

<details><summary>result</summary>

```text
{"error":null,"events":["  0.02 s  touch floating_island#0 fox#9 |player","  0.97 s  touch fox#9 #24 player|pickup","  0.97 s  score fox#9 #24 pickup","  1.25 s  touch floating_island#1 fox#9 |player","  1.68 s  fell fox#9  -18.86646842956543","  1.68 s  died fox#9"],"score":1,"state":"playing","time":2.083332061767578,"track":[{"t":[-1.4739365283844563e-8,0.07811486721038818,2.855556011199951],"time":0.5000001788139343},{"t":[-1.4739365283844563e-8,2.0475006103515625,6.105551719665527],"time":0.9999997019767761},{"t":[0.0007759748841635883,-8.350011825561523,8.244668006896973],"time":1.4999992847442627},{"t":[0.0008302386850118637,-24.35000991821289,9.888290405273438],"time":1.9999988079071045},{"t":[0.0008302386850118637,-27.016674041748047,9.888290405273438],"time":2.083332061767578}],"won":false}
```

</details>

`playset.run_steps` {"path": "fox_islands.js", "inputs": "W38 WJ25 W30 .30"}

<details><summary>result</summary>

```text
{"error":null,"events":["  0.02 s  touch floating_island#0 fox#9 |player","  0.80 s  touch fox#9 #24 player|pickup","  0.80 s  score fox#9 #24 pickup","  1.28 s  touch floating_island#1 fox#9 |player"],"score":1,"state":"playing","time":2.0499987602233887,"track":[{"t":[-1.4739365283844563e-8,0.07811486721038818,2.855556011199951],"time":0.5000001788139343},{"t":[-1.4671321046932917e-8,2.4768357276916504,6.105551719665527],"time":0.9999997019767761},{"t":[0.00012756719661410898,0.5850001573562622,9.2672119140625],"time":1.4999992847442627},{"t":[0.00014093442587181926,0.5849126577377319,9.799798011779785],"time":1.9999988079071045},{"t":[0.00014093442587181926,0.5849126577377319,9.799798011779785],"time":2.0499987602233887}],"won":false}
```

</details>

`playset.run_steps` {"path": "fox_islands.js", "inputs": "W38 WJ6 W50 .20"}

<details><summary>result</summary>

```text
{"error":null,"events":["  0.02 s  touch floating_island#0 fox#9 |player","  0.80 s  touch fox#9 #24 player|pickup","  0.80 s  score fox#9 #24 pickup","  1.60 s  fell fox#9  -18.86646842956543","  1.60 s  died fox#9"],"score":1,"state":"playing","time":1.8999989032745361,"track":[{"t":[-1.4739365283844563e-8,0.07811486721038818,2.855556011199951],"time":0.5000001788139343},{"t":[-1.4671321046932917e-8,0.7617001533508301,6.105551719665527],"time":0.9999997019767761},{"t":[-1.4671321046932917e-8,-10.833551406860352,9.355550765991211],"time":1.4999992847442627},{"t":[-1.4671321046932917e-8,-23.633548736572266,10.88914680480957],"time":1.8999989032745361}],"won":false}
```

</details>

`playset.playtest` {"path": "fox_islands.js", "runs": 2, "set": {"gap": 1.5}, "fixes": false, "skill": "expert"}

<details><summary>result</summary>

```text
{"beatable":false,"bot":"platformer","caps":{"accel":46.312496,"body_height":1.5057502,"gravity":20,"jump_gap":4.708191,"jump_height":2.4944525,"measured":true,"min_turn_radius":0,"run_speed":6.5,"top_speed":6.5},"findings":[{"at":[0.6120407,-7.2741165,7.246741],"code":"unbeatable","message":"no bot won in 2 runs; best progress 23 % (expert platformer, seed 1) at (0.6, -7.3, 7.2)","severity":"error","why":["2 of 2 runs lost: \"Out of lives\" (2x)"]},{"at":[-1,1.45,9.2],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":34,"message":"pickup at (-1.0, 1.5, 9.2) was never taken in 6 runs (spawned at line 34)","severity":"warning"},{"at":[1,1.45,9.2],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":35,"message":"pickup at (1.0, 1.5, 9.2) was never taken in 6 runs (spawned at line 35)","severity":"warning"},{"at":[2,2.15,17.1],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":34,"message":"pickup at (2.0, 2.2, 17.1) was never taken in 6 runs (spawned at line 34)","severity":"warning"},{"at":[4,2.15,17.1],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":35,"message":"pickup at (4.0, 2.2, 17.1) was never taken in 6 runs (spawned at line 35)","severity":"warning"},{"at":[6,2.75,25],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":34,"message":"pickup at (6.0, 2.8, 25.0) was never taken in 6 runs (spawned at line 34)","severity":"warning"},{"at":[8,2.75,25],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":35,"message":"pickup at (8.0, 2.8, 25.0) was never taken in 6 runs (spawned at line 35)","severity":"warning"},{"at":[6,3.35,32.9],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":34,"message":"pickup at (6.0, 3.3, 32.9) was never taken in 6 runs (spawned at line 34)","severity":"warning"},{"at":[8,3.35,32.9],"code":"never_taken","fix":"check that touching it is handled (onTouch with its tag) and that the path to it is clear","line":35,"message":"pickup at (8.0, 3.3, 32.9) was never taken in 6 runs (spawned at line 35)","severity":"warnin
... (4158 more characters)
```

</details>

**Claude:** The bot keeps diving for the floating bonus gem in the gap. I'll put that gem on the start island instead and retest.

`playset.edit_file` {"path": "fox_islands.js", "old_text": "// A bonus gem floating in the gap between the first islands, on the jump arc\ng.spawn(\"gem\", { at: [0, 1.6, step * 0.55 + 0.6], tag: \"pickup\", color: \"white\", spin: 120, bob: 0.15 })", "new_text": "// A first gem on the start island to show the way\ng.spawn(\"gem\", { at: [0, 0.6, 2.5], tag: \"pickup\", color: \"white\", spin: 120, bob: 0.15 })"}

<details><summary>result</summary>

```text
{"path":"fox_islands.js","replaced":1}
```

</details>

`playset.playtest` {"path": "fox_islands.js"}

<details><summary>result</summary>

```text
{"beatable":false,"bot":"platformer","caps":{"accel":46.312496,"body_height":1.5057502,"gravity":20,"jump_gap":4.708191,"jump_height":2.4944525,"measured":true,"min_turn_radius":0,"run_speed":6.5,"top_speed":6.5},"findings":[{"at":[0.8522766,-11.594759,8.636951],"code":"unbeatable","fix":"lower the floor at (-0.6, 4.9, 75.9) by 2.6 m, or add a step between (-0.6, 0.1, -3.2) and (-0.6, 4.9, 75.9); or raise jump_height to 3.9; or g.tune(\"gap\", 1.5) (line 5): no value in 1.5..4.5 hits the band; 1.5 comes closest (novice 100 %, expert 100 %); or g.tune(\"jump\", 3.5) (line 6): no value in 1.6..3.5 hits the band; 3.5 comes closest (novice 0 %, expert 50 %)","max":2.4944525,"message":"no bot won in 24 runs; best progress 47 % (novice platformer, seed 7) at (0.9, -11.6, 8.6)","needs":3.897582,"severity":"error","why":["goal at (0.4, 6.4, 77.5) sits on a ledge 4.8 m above the nearest reachable floor at (-0.6, 0.1, -3.2); max jump is 2.5 m","24 of 24 runs lost: \"Out of lives\" (24x)","re-run with jump_height 3.9 (now 2.5): the expert bot succeeds in 2 of 3 runs"]},{"at":[-1,1.45,10.5],"code":"unreachable","fix":"move the floor at (-1.4, 0.6, 9.6) 9.1 m closer to (-0.9, 0.1, -3.2) (gap 12.8 m, clear 4.0 m), or add a platform in the middle; or raise jump_height to 3.1","line":34,"max":2.4944525,"message":"pickup at (-1.0, 1.5, 10.5): the jump from (-0.9, 0.1, -3.2) to (-1.4, 0.6, 9.6) is a 12.8 m gap and +0.5 m up; the player clears 4.0 m at that height (jump 2.5 m)","needs":3.1180656,"severity":"warning","why":["re-run with jump_height 3.1 (now 2.5): the expert bot succeeds in 3 of 3 runs"]},{"at":[1,1.45,10.5],"code":"unreachable","fix":"move the floor at (0.1, 0.6, 9.6) 9.1 m closer to (-0.2, 0.1, -3.2) (gap 12.8 m, clear 4.0 m), or add a platform in the middle; or raise jump_height to 3.1","line":35,"max":2.4944525,"message":"pickup at (1.0, 1.5, 10.5): the jump from (-0.2, 0.1, -3.2) to (0.1, 0.6, 9.6) is a 12.8 m gap and +0.5 m up; the player clears 4.0 m at that height (jump 2.5 m)","needs":3.1180656,"severity":"warning","why":["re-run with jump_height 3.1 (now 2.5): the expert bot succeeds in 3 of 3 runs"]},{"at":[2,2.15,19.7],"code":"unreachable","fix":"move the floor at (0.8, 1.3, 18.8) 18.8 m closer to (-0.2, 0.1, -3.2) (gap 22.1 m, clear 3.6 m), or add a platform in the middle; or raise jump_height to 6279822.0","line":34,"max":2.4944525,"message":"pickup at (2.0, 2.2, 19.7): the jump from (-0.2, 0.1, -3.2) to (0.8, 1.3, 18.8) is a 22.1 m gap and +1.2 
... (9650 more characters)
```

</details>

**Claude:** Closing the gaps to 1.5 m lets every bot win. I'll try 2.0 m to see if I can keep some challenge.

`playset.playtest` {"path": "fox_islands.js", "set": {"gap": 2}, "fixes": false}

<details><summary>result</summary>

```text
{"beatable":true,"bot":"platformer","caps":{"accel":46.312496,"body_height":1.5057502,"gravity":20,"jump_gap":4.708191,"jump_height":2.4944525,"measured":true,"min_turn_radius":0,"run_speed":6.5,"top_speed":6.5},"findings":[{"code":"too_hard","fix":"aim for novice 40-80 %: wider platforms, slower enemies, more time; see the sweep lines if the game declares g.tune values","message":"novice wins 1/8 while expert wins 6/8: a first-time player will not finish","severity":"warning"},{"at":[0.5430114,1.320554,11.64524],"code":"falls_here","fix":"shorten the gap or widen the landing, add a catch platform under it, or lengthen the run-up so players arrive faster","line":24,"message":"a first-timer misses the jump near (0.5, 1.3, 11.6): 8 of 8 novice runs (good 2/8, expert 2/8) leave the lip at 3 m/s and drop into the 3.1 m gap","severity":"warning","why":["line 24: g.spawn(\"floating_island\", { at: [x, y, z], params: { radius: r, depth: r * 1.4, seed: i + 3 } })"]},{"at":[3.8029947,1.4973043,38.88968],"code":"camera_inside","fix":"move the camera or the checkpoint so they do not overlap; with g.camera.follow, a shorter distance or more height keeps it out of solids behind the player","message":"the camera goes inside the checkpoint in 2 of 28 runs, so the frame is black or one colour: 0.9 s from 25.0 s (novice platformer, seed 5, after no keys for 0.3 s, now W), player at (3.8, 1.5, 38.9), camera at (5.8, 6.2, 33.5)","severity":"warning"},{"at":[0.44323817,-12.939953,17.438864],"code":"loss_cluster","message":"4 of 14 losses \"Out of lives\" within 3 m of (0.4, -12.9, 17.4), after 32 s on average","severity":"info"}],"game":"fox_islands.js","genre":"platformer","goal":"Collect every gem across the sky islands, then reach the flag","loaded":true,"run_list":[{"bot":"platformer","falls":5,"fell_at":[[1.2,1.3,12],[3.7,1.8,21.3],[5,3.2,37.8],[0.3,3.8,46.4]],"message":"Out of lives","outcome":"lost","progress":0.76,"score":11,"seed":1,"skill":"novice","time":47.1},{"bot":"platformer","falls":5,"fell_at":[[0.8,1.3,11.8],[5.2,3.1,38.3],[5,3,38.2],[-0.1,3.8,46.4]],"message":"Out of lives","outcome":"lost","progress":0.81,"score":12,"seed":2,"skill":"novice","time":52.5},{"bot":"platformer","falls":5,"fell_at":[[0.8,1.3,11.6],[0.7,1.3,12.2],[3.7,1.8,21.3],[0,3.6,46.6]],"message":"Out of lives","outcome":"lost","progress":0.72,"score":11,"seed":3,"skill":"novice","time":34.5},{"bot":"platformer","falls":5,"fell_at":[[0.8,1.3,11.7],[0,0.8,3.7],[3.8,1.8,21.3],[5,3.2,37.8]],"m
... (4860 more characters)
```

</details>

**Claude:** At 2.0 m novices win only 1 in 8. I'll set the gap to 1.6 m and move the checkpoint off the camera's path.

`playset.edit_file` {"path": "fox_islands.js", "old_text": "g.tune(\"gap\", 2.8,", "new_text": "g.tune(\"gap\", 1.6,"}

<details><summary>result</summary>

```text
{"path":"fox_islands.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "fox_islands.js", "old_text": "g.spawn(\"checkpoint\", { at: [path[4][0], path[4][1], path[4][2] - 1.5] })", "new_text": "g.spawn(\"checkpoint\", { at: [path[4][0] + 2.2, path[4][1], path[4][2] + 1.2] })"}

<details><summary>result</summary>

```text
{"path":"fox_islands.js","replaced":1}
```

</details>

`playset.playtest` {"path": "fox_islands.js", "fixes": false}

<details><summary>result</summary>

```text
{"beatable":true,"bot":"platformer","caps":{"accel":46.312496,"body_height":1.5057502,"gravity":20,"jump_gap":4.708191,"jump_height":2.4944525,"measured":true,"min_turn_radius":0,"run_speed":6.5,"top_speed":6.5},"findings":[{"at":[0.55355513,1.3283308,10.962113],"code":"falls_here","fix":"shorten the gap or widen the landing, add a catch platform under it, or lengthen the run-up so players arrive faster","line":24,"message":"a first-timer misses the jump near (0.6, 1.3, 11.0): 5 of 8 novice runs (good 2/8, expert 1/8) leave the lip at 3 m/s and drop into the 2.7 m gap","severity":"warning","why":["line 24: g.spawn(\"floating_island\", { at: [x, y, z], params: { radius: r, depth: r * 1.4, seed: i + 3 } })"]},{"at":[0.31988272,5.6287937,67.98578],"code":"boring","fix":"put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch","message":"79 s without a score, pickup, hit or checkpoint (novice platformer, seed 1, from 41 s near (0.3, 5.6, 68.0)); median longest quiet stretch 2 s","severity":"warning"},{"at":[0.55838907,-13.004209,17.102278],"code":"loss_cluster","message":"3 of 10 losses \"Out of lives\" within 3 m of (0.6, -13.0, 17.1), after 39 s on average","severity":"info"},{"at":[0.2537708,-13.448528,8.478116],"code":"loss_cluster","message":"3 of 10 losses \"Out of lives\" within 3 m of (0.3, -13.4, 8.5), after 19 s on average","severity":"info"}],"game":"fox_islands.js","genre":"platformer","goal":"Collect every gem across the sky islands, then reach the flag","loaded":true,"run_list":[{"bot":"platformer","falls":3,"fell_at":[[0.7,1.3,10.8],[5.2,3.1,36.7],[0.6,1.3,10.9]],"outcome":"timeout","progress":0.99,"score":14,"seed":1,"skill":"novice","time":120},{"bot":"platformer","message":"You made it!","outcome":"won","progress":1,"score":15,"seed":2,"skill":"novice","time":22.6},{"bot":"platformer","message":"You made it!","outcome":"won","progress":1,"score":15,"seed":3,"skill":"novice","time":21.6},{"bot":"platformer","message":"You made it!","outcome":"won","progress":1,"score":15,"seed":4,"skill":"novice","time":22.1},{"bot":"platformer","falls":5,"fell_at":[[4.8,3.1,36.5],[5,3.2,36.1],[-1.1,5.4,62.8],[0.4,1.3,11.1]],"message":"Out of lives","outcome":"lost","progress":0.99,"score":11,"seed":5,"skill":"novice","time":46.4},{"bot":"platformer","falls":5,"fell_at":[[4.9,3.1,36.6],[0.5,1.3,11],[0.5,1.3,11],[0.5,1.3,11]],"message":"Out of lives","outcome":"lost","progress":0.64,"score":9,"seed":6,"skill":"novice","time":27.6},{"bo
... (4417 more characters)
```

</details>

`playset.edit_file` {"path": "fox_islands.js", "old_text": "// A first gem on the start island to show the way\ng.spawn(\"gem\", { at: [0, 0.6, 2.5], tag: \"pickup\", color: \"white\", spin: 120, bob: 0.15 })\n", "new_text": ""}

<details><summary>result</summary>

```text
{"path":"fox_islands.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "fox_islands.js", "old_text": "const R = 3.2", "new_text": "const R = 3.6"}

<details><summary>result</summary>

```text
{"path":"fox_islands.js","replaced":1}
```

</details>

`playset.playtest` {"path": "fox_islands.js", "fixes": false}

<details><summary>result</summary>

```text
{"beatable":true,"bot":"platformer","caps":{"accel":46.312496,"body_height":1.5057502,"gravity":20,"jump_gap":4.708191,"jump_height":2.4944525,"measured":true,"min_turn_radius":0,"run_speed":6.5,"top_speed":6.5},"findings":[{"at":[3.7893248,2.0287027,21.42674],"code":"falls_here","fix":"shorten the gap or widen the landing, add a catch platform under it, or lengthen the run-up so players arrive faster","line":24,"message":"a first-timer misses the jump near (3.8, 2.0, 21.4): 3 of 8 novice runs (good 2/8, expert 2/8) leave the lip at 3 m/s and drop into the 2.7 m gap","severity":"warning","why":["line 24: g.spawn(\"floating_island\", { at: [x, y, z], params: { radius: r, depth: r * 1.4, seed: i + 3 } })"]},{"at":[7.5883408,3.2285984,37.13346],"code":"boring","fix":"put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch","message":"97 s without a score, pickup, hit or checkpoint (novice platformer, seed 2, from 23 s near (7.6, 3.2, 37.1)); median longest quiet stretch 3 s","severity":"warning"},{"at":[3.9375453,1.3534033,43.166164],"code":"camera_inside","fix":"move the camera or the checkpoint so they do not overlap; with g.camera.follow, a shorter distance or more height keeps it out of solids behind the player","message":"the camera goes inside the checkpoint in 3 of 28 runs, so the frame is black or one colour: 0.9 s from 16.0 s (good platformer, seed 7, after W+Space for 0.5 s, now W), player at (3.9, 1.4, 43.2), camera at (5.1, 6.2, 37.8)","severity":"warning"},{"at":[3.3969858,-12.260387,28.384972],"code":"loss_cluster","message":"4 of 12 losses \"Out of lives\" within 3 m of (3.4, -12.3, 28.4), after 38 s on average","severity":"info"}],"game":"fox_islands.js","genre":"platformer","goal":"Collect every gem across the sky islands, then reach the flag","loaded":true,"run_list":[{"bot":"platformer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":1,"skill":"novice","time":24.4},{"bot":"platformer","falls":1,"fell_at":[[-2.9,5,66.4]],"outcome":"timeout","progress":0.88,"score":14,"seed":2,"skill":"novice","time":120},{"bot":"platformer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":3,"skill":"novice","time":25.9},{"bot":"platformer","falls":5,"fell_at":[[5,3.1,39.8],[3.7,2,21.6],[5.6,3.2,39.8],[5.1,3,39.9]],"message":"Out of lives","outcome":"lost","progress":0.63,"score":8,"seed":4,"skill":"novice","time":43.9},{"bot":"platformer","falls":1,"fell_at":[[0.7,1.3,12.7]],"message":"
... (4743 more characters)
```

</details>

**Claude:** Novice wins are still low (3/8) because the islands' solid edges are smaller than they look. I'll tighten the gaps a bit more and move the checkpoint again.

`playset.edit_file` {"path": "fox_islands.js", "old_text": "g.tune(\"gap\", 1.6,", "new_text": "g.tune(\"gap\", 1.1,"}

<details><summary>result</summary>

```text
{"path":"fox_islands.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "fox_islands.js", "old_text": "[path[4][0] + 2.2, path[4][1], path[4][2] + 1.2]", "new_text": "[path[4][0] + 1.5, path[4][1], path[4][2] + 2.2]"}

<details><summary>result</summary>

```text
{"path":"fox_islands.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "fox_islands.js", "old_text": "  [0, 0.5, step + 1.3, R],", "new_text": "  [0, 0.5, step + 0.9, R],"}

<details><summary>result</summary>

```text
{"path":"fox_islands.js","replaced":1}
```

</details>

`playset.playtest` {"path": "fox_islands.js"}

<details><summary>result</summary>

```text
{"beatable":true,"bot":"platformer","caps":{"accel":46.312496,"body_height":1.5057502,"gravity":20,"jump_gap":4.708191,"jump_height":2.4944525,"measured":true,"min_turn_radius":0,"run_speed":6.5,"top_speed":6.5},"findings":[{"at":[3.7018352,2.0287647,20.007229],"code":"falls_here","fix":"shorten the gap or widen the landing, add a catch platform under it, or lengthen the run-up so players arrive faster","line":24,"message":"a first-timer misses the jump near (3.7, 2.0, 20.0): 4 of 8 novice runs (good 0/8, expert 1/8) leave the lip at 3 m/s and drop into the 2.2 m gap","severity":"warning","why":["line 24: g.spawn(\"floating_island\", { at: [x, y, z], params: { radius: r, depth: r * 1.4, seed: i + 3 } })"]},{"at":[3.4557538,-12.169668,27.129185],"code":"loss_cluster","message":"2 of 6 losses \"Out of lives\" within 3 m of (3.5, -12.2, 27.1), after 28 s on average","severity":"info"}],"game":"fox_islands.js","genre":"platformer","goal":"Collect every gem across the sky islands, then reach the flag","loaded":true,"run_list":[{"bot":"platformer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":1,"skill":"novice","time":22.2},{"bot":"platformer","falls":2,"fell_at":[[0.1,0.8,3.1],[3.3,2,20]],"message":"You made it!","outcome":"won","progress":1,"score":14,"seed":2,"skill":"novice","time":32},{"bot":"platformer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":3,"skill":"novice","time":22.9},{"bot":"platformer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":4,"skill":"novice","time":22.1},{"bot":"platformer","falls":5,"fell_at":[[0.1,0.8,3.7],[5,3.2,37.5],[3.9,2,20],[0.6,1.3,11.5]],"message":"Out of lives","outcome":"lost","progress":0.61,"score":8,"seed":5,"skill":"novice","time":31.9},{"bot":"platformer","falls":2,"fell_at":[[3.4,2,20.1],[0.4,0.8,2.8]],"message":"You made it!","outcome":"won","progress":1,"score":14,"seed":6,"skill":"novice","time":28.8},{"bot":"platformer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":7,"skill":"novice","time":23},{"bot":"platformer","falls":5,"fell_at":[[3.4,2,20.2],[0.5,0.8,2.7],[4.1,2,20],[-0.1,0.8,2.5]],"message":"Out of lives","outcome":"lost","progress":0.44,"score":4,"seed":8,"skill":"novice","time":24.3},{"bot":"platformer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":1,"skill":"good","time":19.8},{"bot":"platformer","message":"You made it!","outcome":"won","progress":1,"score":14,"seed":2,"skill
... (3489 more characters)
```

</details>

**Claude:** Now novices win 6/8 and good and expert bots win 8/8. Next I'll watch a clip to check how it looks.

`playset.clip` {"path": "fox_islands.js", "seconds": 18}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-fox-islands/219e96bb-50f9-4c14-ac18-3a26ad6d15d1/tool-results/mcp-playset-blob-1797973069668-0ayfd2.png]
{"error":null,"files":[".playset/fox_islands-clip.gif",".playset/fox_islands-clip-sheet.png"]}
```

</details>

**Claude:** It looks good: the fox hops across the islands, picks up gems and wins. Exporting now.

`playset.export_web` {"path": "fox_islands.js", "out": "dist/fox_islands.html", "title": "Fox Islands"}

<details><summary>result</summary>

```text
{"out":"dist/fox_islands.html"}
```

</details>

**Claude:** I made **Fox Islands**, a 3D platformer where a little fox hops across floating sky islands, and exported it as a web page. Bots can beat it at every skill level.

**Files**
- Game source: `fox_islands.js`
- Web page: `dist/fox_islands.html`, a single file you open from disk in a browser.
- Recorded clip: `.playset/fox_islands-clip.gif`

**The game**
- You play a fox on a chain of 9 islands floating above a sea of clouds at golden hour. The islands zig-zag and climb steadily toward the finish.
- 14 gems sit on the 7 middle islands. You have to collect all of them before the flag on the last island counts.
- There's a checkpoint halfway, you have 5 lives, and falling off costs a life.
- Controls: WASD to move, Space to jump (hold it to jump higher), Shift to run.
- It has jump sounds, dust when you land, and upbeat music.

**Playtest results (8 bot runs per skill level)**

| Skill | Wins | Typical time |
|---|---|---|
| Novice | 6/8 | about 23 s |
| Good | 8/8 | about 20 s |
| Expert | 8/8 | about 17 s |

**Tuning that got it there**
- **Gap size:** the islands' solid edges are about half a metre smaller than they look, so jumps were longer than they seemed. At the first spacing no bot could win. I narrowed the gaps from 2.8 m to 1.1 m and made the middle islands a bit bigger.
- **Floating bonus gem:** I first put a gem in the air between the first two islands, but bots kept jumping for it and falling. I took it out.
- **Checkpoint:** the camera sometimes ended up inside it and showed a blank frame, so I moved it to a spot where that shouldn't happen. It didn't come up again in the last playtest.

**Still rough**
- The jump with a sideways step around the third island is the hardest one: 4 of 8 novice runs fell there at least once.
- A bot that wanders aimlessly still falls off the start island. That's expected, since there are no rails at the island edges.

To make it harder, raise `gap` (line 5, currently 1.1). At 2.0, novices won only 1 in 8 runs.

