# How Claude Code made Skeleton Siege

Model `claude-opus-5-5`, 12.6 minutes, 1 message(s) from the person, 53 agent turns, 51 tool calls. Claude Code (claude -p) in a new empty folder with no settings, CLAUDE.md, memory or skills; its only tools were the playset MCP server's.

Images the agent looked at are left out here; the raw session is in `transcript.jsonl.gz`.

---

**Person:** Use playset to make a twin-stick shooter where a little robot defends a castle courtyard from waves of skeletons, then export it as a web page.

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

`playset.new_game` {"path": "games/skeleton-siege.js", "genre": "twinstick"}

<details><summary>result</summary>

```text
{"genre":"twinstick","path":"games/skeleton-siege.js"}
```

</details>

`playset.api_search` {"query": "castle"}

<details><summary>result</summary>

```text
kit castle:
castle_wall (building): crenellated castle wall segment along x; params color, length. g.spawn("castle_wall", { at: [0, 0, 0], size: 6.0 })  // as built 6.0 x 4.1 x 1.7 m (w h d), at is the base
castle_tower (building): castle corner tower with battlements; params color, roof, roof_color. g.spawn("castle_tower", { at: [0, 0, 0], size: 10.6 })  // as built 4.2 x 10.6 x 4.1 m (w h d), at is the base
tower (building): round stone tower with cone roof; params seed, color (roof). g.spawn("tower", { at: [0, 0, 0], size: 11.9 })  // as built 4.0 x 11.9 x 4.1 m (w h d), at is the base
knight (character): armoured knight with sword and shield (Biped); params color (plume/cloth). g.spawn("knight", { at: [0, 0, 0], size: 1.6 })  // as built 1.3 x 1.6 x 0.7 m (w h d), at is the base
wizard (character): wizard with hat and staff (Biped); params color. g.spawn("wizard", { at: [0, 0, 0], size: 1.9 })  // as built 1.0 x 1.9 x 1.0 m (w h d), at is the base
bridge (building): arched wooden bridge along z; params color, length. g.spawn("bridge", { at: [0, 0, 0], size: 7.1 })  // as built 2.6 x 2.4 x 7.1 m (w h d), at is 0.2 m above the bottom
flag (prop): goal flag on a pole, cloth sways; params color, height. g.spawn("flag", { at: [0, 0, 0], size: 3.1 })  // as built 1.5 x 3.1 x 0.6 m (w h d), at is the base
cannon (prop): cannon, part recoil, socket muzzle; params color. g.spawn("cannon", { at: [0, 0, 0], size: 1.5 })  // as built 0.9 x 1.2 x 1.5 m (w h d), at is the base
house (building): cottage with gable roof; params seed, color (roof), wall, variant 0-2. g.spawn("house", { at: [0, 0, 0], size: 4.4 })  // as built 4.4 x 4.2 x 4.0 m (w h d), at is the base
market_stall (building): market stall with striped awning; params color. g.spawn("market_stall", { at: [0, 0, 0], size: 2.8 })  // as built 2.8 x 2.5 x 1.8 m (w h d), at is the base
well (prop): stone well with roof; params color. g.spawn("well", { at: [0, 0, 0], size: 2.4 })  // as built 2.2 x 2.4 x 1.9 m (w h d), at is the base
sky golden: the default: low warm sun, long shadows, golden light. g.world({ sky: "golden" })
music epic: heroic minor-key loop, 100 bpm: adventures, battles, space. g.music("epic")
sfx swing: weapon swing through the air. g.sfx("swing")
sfx hit: punchy impact when something is struck. g.sfx("hit")
sfx cannon: heavy cannon blast. g.sfx("cannon")
sfx bow: bow string release. g.sfx("bow")
fx smoke: rising smoke plume (continuous). g.fx("smoke", pos)
fx explosion: fireball burst with
... (223 more characters)
```

</details>

`playset.read_file` {"path": "games/skeleton-siege.js"}

<details><summary>result</summary>

```text
{"lines":28,"path":"games/skeleton-siege.js"}
```

</details>

`playset.read_file` {"path": "games/skeleton-siege.js", "offset": 1, "limit": 100}

<details><summary>result</summary>

```text
{"lines":28,"path":"games/skeleton-siege.js"}
```

</details>

`playset.write_file` {"path": "games/skeleton-siege.js", "content": "// Skeleton Siege: a little robot holds the castle courtyard against waves of skeletons.\ng.title(\"Skeleton Siege\", { goal: \"Survive all 5 waves of skeletons storming the courtyard\" })\ng.world({ sky: \"sunset\", ground: \"#7a7466\", fog: 0.25, decor: false, bloom: 0.4 })\n\nconst WAVES = g.tune(\"waves\", 5, { min: 3, max: 8 })\nconst BASE = g.t
... (4065 more characters)

<details><summary>result</summary>

```text
{"lines":108,"path":"games/skeleton-siege.js"}
```

</details>

`playset.check` {"path": "games/skeleton-siege.js", "seconds": 10}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/db5aaf3e-dbf6-40bf-a8cb-a1720e165b6c/tool-results/mcp-playset-blob-1797974661094-7zytgu.png]
{"beatable":false,"bot":"twinstick","caps":{"accel":106.87494,"body_height":1.6468532,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":0,"run_speed":7.499996,"top_speed":7.499996},"findings":[{"code":"unknown_color","fix":"known color names: red, crimson, orange, amber, yellow, gold, lime, grass, green, forest, mint, teal, cyan, sky, blue, navy, indigo, violet, purple, plum, pink, rose, brown, wood, ...","line":34,"message":"line 34: unknown color \"royalblue\"","severity":"error"},{"code":"unknown_sfx","fix":"known sfx names: jump, double_jump, land, step, coin, gem, pickup, powerup, heal, hit, hurt, death, explosion, small_explosion, laser, shoot, shotgun, click, select, back, win, lose, whoosh, dash, ...","line":53,"message":"line 53: unknown sfx \"horn\"","severity":"error"},{"code":"unknown_color","fix":"known color names: red, crimson, orange, amber, yellow, gold, lime, grass, green, forest, mint, teal, cyan, sky, blue, navy, indigo, violet, purple, plum, pink, rose, brown, wood, ...","line":68,"message":"line 68: unknown color \"gray\"","severity":"error"},{"code":"unknown_color","fix":"known color names: red, crimson, orange, amber, yellow, gold, lime, grass, green, forest, mint, teal, cyan, sky, blue, navy, indigo, violet, purple, plum, pink, rose, brown, wood, ...","line":98,"message":"line 98: unknown color \"ivory\"","severity":"error"},{"code":"script_error","line":53,"message":"g.sfx: unknown sound \"horn\". Did you mean \"coin\"? Sounds: jump, double_jump, land, step, coin, gem, pickup, powerup, heal, hit, hurt, death, explosion, small_explosion, laser, shoot, shotgun, click, select, back, win, lose, whoosh, dash, splash, bounce, boing, boost, countdown, go, alarm, magic, door, chest, build, place, harvest, water_pour, plant, swing, bow, cannon, enemy_die, level_up, ui_hover, error, pop, punch, throw, unlock, checkpoint, tick. at line 53:5 in 3 of 3 runs, first after 3.0 s (good idle, seed 1)","severity":"error","why":["line 53: g.sfx(\"horn\", { volume: 0.7 })"]},{"code":"unknown_api","fix":"did you mean g.health?","line":39,"message":"line 39: g.maxHealth is not part of the API","severity":"warning"},{"code":"controls_hint","fix":"make the hint name the key that does it, or handle Click in the script (g.onKey or g.
... (659 more characters)
```

</details>

**Claude:** Fixing a few name errors and checking how twinstick firing works.

`playset.api_search` {"query": "twinstick"}

<details><summary>result</summary>

```text
controllers: twinstick
AGENTS.md:199: g.spawn("robot", { control: "twinstick", tag: "player" })     // move + aim with mouse, fire
AGENTS.md:209: | `twinstick` | WASD move, mouse aim, click fire, Shift dash | `speed` 7.5, `dash` 16 |
AGENTS.md:340: (auto turn behind movement; off by default when following a `topdown` or `twinstick` walker), `yaw`.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "g.health = 6; g.maxHealth = 6\n", "new_text": "g.health = 6\nconst MAX_HP = 6\nconst FIRE_RATE = g.tune(\"fire_rate\", 0.18, { min: 0.08, max: 0.4 })\nlet cooldown = 0\ng.onUpdate((dt) => {\n  cooldown -= dt\n  if (g.state !== \"playing\" || !g.input.fire || cooldown > 0) return\n  cooldown = FIRE_RATE\n  const f = hero.forward\n  g.shoot([hero.pos.
... (193 more characters)

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "g.health < g.maxHealth", "new_text": "g.health < MAX_HP"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "Math.min(g.maxHealth, ", "new_text": "Math.min(MAX_HP, "}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "g.sfx(\"horn\", { volume: 0.7 })", "new_text": "g.sfx(\"alarm\", { volume: 0.6 })"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "color: \"royalblue\"", "new_text": "color: \"blue\""}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "{ color: \"gray\" }", "new_text": "{ color: \"#9a9a9a\" }"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "{ color: \"ivory\" }", "new_text": "{ color: \"#f4f0e0\" }"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.check` {"path": "games/skeleton-siege.js", "seconds": 12}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/db5aaf3e-dbf6-40bf-a8cb-a1720e165b6c/tool-results/mcp-playset-blob-1797974673486-u18zhf.png]
{"beatable":false,"bot":"twinstick","caps":{"accel":106.87494,"body_height":1.6468532,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":0,"run_speed":7.499996,"top_speed":7.499996},"findings":[{"code":"script_error","line":49,"message":"g.shoot(from, velocity, opts): expected [x, y, z], got an array of 3. at line 49:25 in 2 of 3 runs, first after 3.2 s (good twinstick, seed 2)","severity":"error","why":["line 49: { damage: 1, owner: hero, prefab: \"sphere\" })"]},{"at":[13.820764,0.85595804,-13.0938635],"code":"camera_inside","fix":"move the camera or the castle_tower so they do not overlap; with g.camera.follow, a shorter distance or more height keeps it out of solids behind the player","message":"holding S+A (back and left) from the start puts the camera inside the castle_tower for 1.2 s from 2.7 s, so the frame is black: player at (13.8, 0.9, -13.1), camera at (13.8, 3.0, -13.3)","severity":"warning"}],"game":"skeleton-siege.js","genre":"twinstick","goal":"Survive all 5 waves of skeletons storming the courtyard","loaded":true,"runs":3,"sim_seconds":15.183321,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[{"line":5,"max":8,"min":3,"name":"waves","value":5},{"line":6,"max":10,"min":3,"name":"wave_size","value":5},{"line":7,"max":4.5,"min":1.5,"name":"skeleton_speed","value":2.6},{"line":41,"max":0.4,"min":0.08,"name":"fire_rate","value":0.18}],"verdict":"NOT ok: 1 error, 1 warning; fix the errors first","wall_ms":337.33572}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "  const f = hero.forward\n  g.shoot([hero.pos.x + f.x * 0.7, 1.0, hero.pos.z + f.z * 0.7], [f.x * 24, 0, f.z * 24],\n    { damage: 1, owner: hero, prefab: \"sphere\" })", "new_text": "  const a = g.rad(hero.yaw)\n  const dx = Math.sin(a), dz = Math.cos(a)\n  hero.shoot([dx, 0, dz], { speed: 24, damage: 1 })"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "[[-H, -H], [H, -H], [-H, H], [H, H]]", "new_text": "[[-H - 1.5, -H - 1.5], [H + 1.5, -H - 1.5], [-H - 1.5, H + 1.5], [H + 1.5, H + 1.5]]"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.check` {"path": "games/skeleton-siege.js", "seconds": 12}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/db5aaf3e-dbf6-40bf-a8cb-a1720e165b6c/tool-results/mcp-playset-blob-1797974682161-kf6sp8.png]
{"beatable":false,"bot":"twinstick","caps":{"accel":106.87494,"body_height":1.6468532,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":0,"run_speed":7.499996,"top_speed":7.499996},"findings":[{"code":"unknown_api","fix":"did you mean g.ray?","line":47,"message":"line 47: g.rad is not part of the API","severity":"warning"},{"at":[13.8387985,0.855958,-13.882898],"code":"camera_inside","fix":"move the camera or the castle_wall so they do not overlap; with g.camera.follow, a shorter distance or more height keeps it out of solids behind the player","message":"holding S+A (back and left) from the start puts the camera inside the castle_wall for 1.0 s from 2.9 s, so the frame is black: player at (13.8, 0.9, -13.9), camera at (13.9, 3.0, -14.1)","severity":"warning"}],"game":"skeleton-siege.js","genre":"twinstick","goal":"Survive all 5 waves of skeletons storming the courtyard","loaded":true,"runs":3,"sim_seconds":35.633305,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[{"line":5,"max":8,"min":3,"name":"waves","value":5},{"line":6,"max":10,"min":3,"name":"wave_size","value":5},{"line":7,"max":4.5,"min":1.5,"name":"skeleton_speed","value":2.6},{"line":41,"max":0.4,"min":0.08,"name":"fire_rate","value":0.18}],"verdict":"ok (2 warnings); next: playtest for win rates and difficulty","wall_ms":372.13666}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "  const a = g.rad(hero.yaw)", "new_text": "  const a = hero.yaw * Math.PI / 180"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "// gate pillars with torches", "new_text": "// invisible buffer along the south wall so the camera behind the robot never ends up inside it\nfor (const s of [-1, 1]) g.spawn(\"block\", { at: [s * 9, 0, -H + 1.6], size: [12, 2, 1.6], visible: false })\n// gate pillars with torches"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.check` {"path": "games/skeleton-siege.js", "seconds": 12}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/db5aaf3e-dbf6-40bf-a8cb-a1720e165b6c/tool-results/mcp-playset-blob-1797974691119-0saqxw.png]
{"beatable":false,"bot":"twinstick","caps":{"accel":106.87494,"body_height":1.6468532,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":0,"run_speed":7.499996,"top_speed":7.499996},"findings":[],"game":"skeleton-siege.js","genre":"twinstick","goal":"Survive all 5 waves of skeletons storming the courtyard","loaded":true,"runs":3,"sim_seconds":35.69997,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[{"line":5,"max":8,"min":3,"name":"waves","value":5},{"line":6,"max":10,"min":3,"name":"wave_size","value":5},{"line":7,"max":4.5,"min":1.5,"name":"skeleton_speed","value":2.6},{"line":43,"max":0.4,"min":0.08,"name":"fire_rate","value":0.18}],"verdict":"ok (0 warnings); next: playtest for win rates and difficulty","wall_ms":378.18704}
```

</details>

**Claude:** Checks pass now. Next I'm running the bot playtest to see if the game can be won.

`playset.playtest` {"path": "games/skeleton-siege.js", "runs": 8, "seconds": 180}

<details><summary>result</summary>

```text
{"beatable":true,"bot":"twinstick","caps":{"accel":106.87494,"body_height":1.6468532,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":0,"run_speed":7.499996,"top_speed":7.499996},"findings":[{"at":[-2.4044647,0.85595775,3.0429027],"code":"stuck","fix":"widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)","message":"players get stuck at (-2.4, 0.9, 3.0): 17 of 24 runs pushed for 14.9 s on average without moving 1 m","severity":"warning","why":["nearest solid: a 0.9 x 1.0 x 0.9 m block at (-7.0, 0.5, 7.2)"]},{"at":[-116.74977,0.8059567,-88.99165],"code":"boring","fix":"put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch","message":"158 s without a score, pickup, hit or checkpoint (expert twinstick, seed 1, from 22 s near (-116.7, 0.8, -89.0)); median longest quiet stretch 6 s","severity":"warning"},{"at":[2.711676,1.6468505,-13.72956],"code":"launched","fix":"watch it with run_steps on that seed; this is usually an engine physics problem (an overlap pushed apart too hard), so report the game, seed and time","message":"the player shoots up at 50 m/s in 1 of 28 runs: at 60.9 s (good explorer, seed 504) near (2.7, 1.6, -13.7); no jump is that fast, so a body pushed it out","severity":"warning"},{"at":[-10.408278,0.8059557,16.207863],"code":"camera_inside","fix":"move the camera or the castle_wall so they do not overlap; with g.camera.follow, a shorter distance or more height keeps it out of solids behind the player","message":"the camera goes inside the castle_wall in 2 of 28 runs, so the frame is black or one colour: 2.5 s from 31.4 s (good explorer, seed 504, after D for 0.8 s, now S+D), player at (-10.4, 0.8, 16.2), camera at (-10.4, 2.9, 15.7)","severity":"warning"},{"at":[-15.543215,-3.891954,-123.50221],"code":"camera_sky","fix":"fix the launch first (see the launched finding)","message":"the camera shows only sky in 4 of 28 runs: 1.0 s from 151.9 s (good explorer, seed 504), player at (-15.5, -3.9, -123.5), camera at (-15.0, 7.5, -131.9)","severity":"warning","why":["the player had been launched upward at 50 m/s (see launched)"]}],"game":"skeleton-siege.js","genre":"twinstick","goal":"Survive all 5 waves of skeletons storming the courtyard","loaded":true,"run_list":[{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":55,"seed":1,"skill":"novice","time":79.7},{"bot":"twinstick","message":"The courtyard holds!","outcome":"
... (4502 more characters)
```

</details>

**Claude:** Winnable by all bots but too easy, and players can wander out the gates. Tightening it up.

`playset.read_file` {"path": "games/skeleton-siege.js", "offset": 1, "limit": 130}

<details><summary>result</summary>

```text
{"lines":122,"path":"games/skeleton-siege.js"}
```

</details>

**Claude:** Edits made blind since read_file returns no content; I'll match strings I wrote.

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "// gate pillars with torches", "new_text": "// the gates are barred from outside: invisible stops keep the robot in the courtyard\ng.spawn(\"block\", { at: [0, 0, H], size: [6, 3, 1.7], visible: false })\ng.spawn(\"block\", { at: [0, 0, -H + 0.4], size: [6, 3, 2.4], visible: false })\ng.spawn(\"block\", { at: [H, 0, 0], size: [1.7, 3, 6], visible: f
... (114 more characters)

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "const GATES = [[0, H - 1.2], [0, -H + 1.2], [H - 1.2, 0], [-H + 1.2, 0]]", "new_text": "const GATES = [[0, H - 1.8], [0, -H + 2.6], [H - 1.8, 0], [-H + 1.8, 0]]"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "    const px = gx * (H + 0.2) / (H - 1.2) + along[0] * s * 3.4\n    const pz = gz * (H + 0.2) / (H - 1.2) + along[1] * s * 3.4", "new_text": "    const px = Math.sign(gx) * (H + 1.2) + along[0] * s * 3.4\n    const pz = Math.sign(gz) * (H + 1.2) + along[1] * s * 3.4"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "g.spawn(\"flag\", { at: [-3, 0, 3], params: { color: \"blue\" } })", "new_text": "g.spawn(\"flag\", { at: [-3, 0, 3], params: { color: \"blue\" }, body: \"none\" })"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "  const [gx, gz] = g.pick(GATES)\n  const big", "new_text": "  // never pop a skeleton out right on top of the robot\n  const open = GATES.filter(([x, z]) => g.distXZ([x, 0, z], hero.pos) > 4)\n  const [gx, gz] = g.pick(open.length ? open : GATES)\n  const big"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "  g.fx(\"puff\", sk.pos, { color: \"#9a9a9a\" })", "new_text": "  sk.data.big = big\n  g.fx(\"puff\", sk.pos, { color: \"#9a9a9a\" })"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "e.scale > 1.2 ? 5 : 1", "new_text": "e.data.big ? 5 : 1"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "  toSpawn = Math.round(BASE + (wave - 1) * 3)", "new_text": "  toSpawn = Math.round(BASE + (wave - 1) * 4)"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "\"skeleton_speed\", 2.6,", "new_text": "\"skeleton_speed\", 3.2,"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "\"wave_size\", 5,", "new_text": "\"wave_size\", 6,"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "[0, -H + 2.6]", "new_text": "[0, -H + 3.2]"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.check` {"path": "games/skeleton-siege.js", "seconds": 15}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/db5aaf3e-dbf6-40bf-a8cb-a1720e165b6c/tool-results/mcp-playset-blob-1797974718178-2bkzb2.png]
{"beatable":false,"bot":"twinstick","caps":{"accel":106.87494,"body_height":1.6468532,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":0,"run_speed":7.499996,"top_speed":7.499996},"findings":[],"game":"skeleton-siege.js","genre":"twinstick","goal":"Survive all 5 waves of skeletons storming the courtyard","loaded":true,"runs":3,"sim_seconds":44.466503,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[{"line":5,"max":8,"min":3,"name":"waves","value":5},{"line":6,"max":10,"min":3,"name":"wave_size","value":6},{"line":7,"max":4.5,"min":1.5,"name":"skeleton_speed","value":3.2},{"line":48,"max":0.4,"min":0.08,"name":"fire_rate","value":0.18}],"verdict":"ok (0 warnings); next: playtest for win rates and difficulty","wall_ms":407.53314}
```

</details>

`playset.playtest` {"path": "games/skeleton-siege.js", "runs": 8, "seconds": 180}

<details><summary>result</summary>

```text
{"beatable":true,"bot":"twinstick","caps":{"accel":106.87494,"body_height":1.6468532,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":0,"run_speed":7.499996,"top_speed":7.499996},"findings":[{"at":[-2.537527,0.8559573,2.9498293],"code":"stuck","fix":"widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)","message":"players get stuck at (-2.5, 0.9, 2.9): 17 of 24 runs pushed for 22.6 s on average without moving 1 m","severity":"warning","why":["nearest solid: a 0.9 x 1.0 x 0.9 m block at (-7.0, 0.5, 7.2)"]},{"at":[-8.111913,0.8559578,-8.247724],"code":"boring","fix":"put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch","message":"94 s without a score, pickup, hit or checkpoint (novice twinstick, seed 8, from 81 s near (-8.1, 0.9, -8.2)); median longest quiet stretch 5 s","severity":"warning"},{"at":[12.92977,0.85595745,-11.443914],"code":"loss_cluster","message":"2 of 4 losses \"Out of lives\" within 3 m of (12.9, 0.9, -11.4), after 137 s on average","severity":"info"}],"game":"skeleton-siege.js","genre":"twinstick","goal":"Survive all 5 waves of skeletons storming the courtyard","loaded":true,"run_list":[{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":150,"seed":1,"skill":"novice","time":91.1},{"bot":"twinstick","outcome":"timeout","progress":0.82,"score":139,"seed":2,"skill":"novice","time":175.2},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":146,"seed":3,"skill":"novice","time":88},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":190,"seed":4,"skill":"novice","time":91.6},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":150,"seed":5,"skill":"novice","time":90.6},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":162,"seed":6,"skill":"novice","time":89.6},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":150,"seed":7,"skill":"novice","time":90.6},{"bot":"twinstick","outcome":"timeout","progress":0.82,"score":94,"seed":8,"skill":"novice","time":176.7},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":138,"seed":1,"skill":"good","time":82.2},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":146,"seed":2,"skill":"good","time":80.5},{"bot":"twinstick"
... (3257 more characters)
```

</details>

**Claude:** Beatable at all skill levels now. A few novice runs stall on the last wave, and there's a stuck spot at the flag, so I'm adding a fix for stuck skeletons and moving the flag.

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "g.spawn(\"flag\", { at: [-3, 0, 3], params: { color: \"blue\" }, body: \"none\" })", "new_text": "g.spawn(\"flag\", { at: [-12, 0, 11.5], params: { color: \"blue\" } })"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "  g.score += e.data.big ? 5 : 1", "new_text": "  if (e.data.big) g.score += 4"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "g.onDeath(\"enemy\", (e) => {", "new_text": "// skeletons snagged on cover (or squeezed outside the walls) climb back in through a gate\ng.every(2, () => {\n  for (const e of g.all(\"enemy\")) {\n    const p = e.pos\n    const outside = Math.abs(p.x) > H - 0.5 || Math.abs(p.z) > H - 0.5\n    const last = e.data.last\n    const stuck = last && g.dist
... (294 more characters)

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.playtest` {"path": "games/skeleton-siege.js", "runs": 8, "seconds": 180}

<details><summary>result</summary>

```text
{"beatable":true,"bot":"twinstick","caps":{"accel":106.87494,"body_height":1.6468532,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":0,"run_speed":7.499996,"top_speed":7.499996},"findings":[{"at":[-11.124087,0.8559576,11.172578],"code":"stuck","fix":"widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)","message":"players get stuck at (-11.1, 0.9, 11.2): 18 of 24 runs pushed for 15.3 s on average without moving 1 m","severity":"warning","why":["nearest solid: a 6.0 x 4.1 x 1.7 m block at (-12.0, 2.0, 15.0)"]},{"at":[-11.047368,0.85595804,5.0544596],"code":"stuck","fix":"widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)","message":"players get stuck at (-11.0, 0.9, 5.1): 5 of 24 runs pushed for 5.6 s on average without moving 1 m","severity":"warning","why":["nearest solid: a 0.9 x 1.0 x 0.9 m block at (-11.0, 0.5, 2.0)"]},{"at":[-10.729345,0.8559576,8.480949],"code":"stuck","fix":"widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)","message":"players get stuck at (-10.7, 0.9, 8.5): 2 of 24 runs pushed for 6.7 s on average without moving 1 m","severity":"warning","why":["nearest solid: a 1.0 x 1.0 x 1.0 m block at (-8.0, 0.5, 6.0)"]},{"at":[4.9721766,0.8559586,11.188559],"code":"boring","fix":"put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch","message":"108 s without a score, pickup, hit or checkpoint (novice twinstick, seed 7, from 69 s near (5.0, 0.9, 11.2)); median longest quiet stretch 5 s","severity":"warning"}],"game":"skeleton-siege.js","genre":"twinstick","goal":"Survive all 5 waves of skeletons storming the courtyard","loaded":true,"run_list":[{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":88,"seed":1,"skill":"novice","time":103.6},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":68,"seed":2,"skill":"novice","time":96.2},{"bot":"twinstick","outcome":"timeout","progress":0.96,"score":92,"seed":3,"skill":"novice","time":174.8},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":84,"seed":4,"skill":"novice","time":91.4},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":76,"seed":5,"skill":"novice","time":98.3},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":80,"seed":6,"
... (3768 more characters)
```

</details>

**Claude:** The bot was treating the flag as a goal, so I'm swapping it for a banner-free decoration.

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "g.spawn(\"flag\", { at: [-12, 0, 11.5], params: { color: \"blue\" } })", "new_text": "g.spawn(\"cannon\", { at: [-11, 0, 11], rot: 135 })\ng.spawn(\"cannon\", { at: [11, 0, 11], rot: -135 })"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.playtest` {"path": "games/skeleton-siege.js", "runs": 8, "seconds": 180}

<details><summary>result</summary>

```text
{"beatable":true,"bot":"twinstick","caps":{"accel":106.87494,"body_height":1.6468532,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":0,"run_speed":7.499996,"top_speed":7.499996},"findings":[{"at":[-10.793747,0.855958,8.004719],"code":"stuck","fix":"widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)","message":"players get stuck at (-10.8, 0.9, 8.0): 4 of 24 runs pushed for 9.4 s on average without moving 1 m","severity":"warning","why":["nearest solid: a 1.7 x 1.2 x 1.7 m block at (-10.9, 0.6, 10.9)"]},{"at":[-10.9791765,0.8559579,4.6594815],"code":"stuck","fix":"widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)","message":"players get stuck at (-11.0, 0.9, 4.7): 4 of 24 runs pushed for 3.3 s on average without moving 1 m","severity":"warning","why":["nearest solid: a 0.9 x 1.0 x 0.9 m block at (-11.0, 0.5, 2.0)"]},{"at":[12.296367,0.85595787,-1.7083108],"code":"boring","fix":"put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch","message":"145 s without a score, pickup, hit or checkpoint (good twinstick, seed 2, from 34 s near (12.3, 0.9, -1.7)); median longest quiet stretch 6 s","severity":"warning"}],"game":"skeleton-siege.js","genre":"twinstick","goal":"Survive all 5 waves of skeletons storming the courtyard","loaded":true,"run_list":[{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":80,"seed":1,"skill":"novice","time":90.5},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":76,"seed":2,"skill":"novice","time":91.9},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":64,"seed":3,"skill":"novice","time":99.9},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":88,"seed":4,"skill":"novice","time":89.3},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":72,"seed":5,"skill":"novice","time":94.7},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":40,"seed":6,"skill":"novice","time":85.4},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":84,"seed":7,"skill":"novice","time":84.9},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":96,"seed":8,"skill":"novice","time":103.5},{"bot":"twinstick","message":"The courtyard hold
... (3409 more characters)
```

</details>

**Claude:** Down to 1 stalled run out of 24. Next I'm checking how it looks.

`playset.clip` {"path": "games/skeleton-siege.js", "seconds": 8, "start": 30}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/db5aaf3e-dbf6-40bf-a8cb-a1720e165b6c/tool-results/mcp-playset-blob-1797975061478-8sac1x.png]
{"error":null,"files":["games/.playset/skeleton-siege-clip.gif","games/.playset/skeleton-siege-clip-sheet.png"]}
```

</details>

**Claude:** Kills aren't adding to the score (my earlier read was wrong), and the HUD text overlaps the lives counter. Fixing both, then zooming the camera out a little.

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "  if (e.data.big) g.score += 4", "new_text": "  g.score += e.data.big ? 5 : 1"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "    { at: \"top-right\", size: 24 })", "new_text": "    { at: \"top\", y: 14, size: 26 })"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "g.health = 6\n", "new_text": "g.health = 6\ng.camera.topdown(hero, { distance: 16 })\n"}

<details><summary>result</summary>

```text
{"path":"games/skeleton-siege.js","replaced":1}
```

</details>

`playset.screenshot` {"path": "games/skeleton-siege.js", "at": 55}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/db5aaf3e-dbf6-40bf-a8cb-a1720e165b6c/tool-results/mcp-playset-blob-1797975070496-d4m0j8.png]
{"error":null,"path":"games/.playset/skeleton-siege-shot.png"}
```

</details>

**Claude:** That looks good: you can see the courtyard walls, torches, well, stall and a skeleton coming in. Running a final check and playtest.

---

**Person:** Your response above was cut off mid-stream. Resume directly from where it stops — no apology, no recap. If none of it survived, answer the request from the start.

`playset.check` {"path": "games/skeleton-siege.js", "seconds": 15}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/db5aaf3e-dbf6-40bf-a8cb-a1720e165b6c/tool-results/mcp-playset-blob-1797975374477-nguuec.png]
{"beatable":false,"bot":"twinstick","caps":{"accel":106.87494,"body_height":1.6468532,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":0,"run_speed":7.499996,"top_speed":7.499996},"findings":[],"game":"skeleton-siege.js","genre":"twinstick","goal":"Survive all 5 waves of skeletons storming the courtyard","loaded":true,"runs":3,"sim_seconds":44.399837,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[{"line":5,"max":8,"min":3,"name":"waves","value":5},{"line":6,"max":10,"min":3,"name":"wave_size","value":6},{"line":7,"max":4.5,"min":1.5,"name":"skeleton_speed","value":3.2},{"line":50,"max":0.4,"min":0.08,"name":"fire_rate","value":0.18}],"verdict":"ok (0 warnings); next: playtest for win rates and difficulty","wall_ms":405.24747}
```

</details>

`playset.playtest` {"path": "games/skeleton-siege.js", "runs": 8, "seconds": 180, "fixes": false}

<details><summary>result</summary>

```text
{"beatable":true,"bot":"twinstick","caps":{"accel":106.87494,"body_height":1.6468532,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":0,"run_speed":7.499996,"top_speed":7.499996},"findings":[{"at":[-10.793747,0.855958,8.004719],"code":"stuck","fix":"widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)","message":"players get stuck at (-10.8, 0.9, 8.0): 4 of 24 runs pushed for 9.4 s on average without moving 1 m","severity":"warning","why":["nearest solid: a 1.7 x 1.2 x 1.7 m block at (-10.9, 0.6, 10.9)"]},{"at":[-10.9791765,0.8559579,4.6594815],"code":"stuck","fix":"widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)","message":"players get stuck at (-11.0, 0.9, 4.7): 4 of 24 runs pushed for 3.3 s on average without moving 1 m","severity":"warning","why":["nearest solid: a 0.9 x 1.0 x 0.9 m block at (-11.0, 0.5, 2.0)"]},{"at":[12.296367,0.85595787,-1.7083108],"code":"boring","fix":"put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch","message":"145 s without a score, pickup, hit or checkpoint (good twinstick, seed 2, from 34 s near (12.3, 0.9, -1.7)); median longest quiet stretch 6 s","severity":"warning"},{"at":[13.516342,0.855958,-12.325102],"code":"loss_cluster","message":"2 of 4 losses \"Out of lives\" within 3 m of (13.5, 0.9, -12.3), after 97 s on average","severity":"info"}],"game":"skeleton-siege.js","genre":"twinstick","goal":"Survive all 5 waves of skeletons storming the courtyard","loaded":true,"run_list":[{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":150,"seed":1,"skill":"novice","time":90.5},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":146,"seed":2,"skill":"novice","time":91.9},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":134,"seed":3,"skill":"novice","time":99.9},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":158,"seed":4,"skill":"novice","time":89.3},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":142,"seed":5,"skill":"novice","time":94.7},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":110,"seed":6,"skill":"novice","time":85.4},{"bot":"twinstick","message":"The courtyard holds!","outcome":"won","progress":1,"score":154,"seed":7,"skill":"novice","time":8
... (3616 more characters)
```

</details>

**Claude:** Clean check, and 23 of 24 bot runs win. Exporting.

`playset.export_web` {"path": "games/skeleton-siege.js", "out": "dist/skeleton-siege.html", "title": "Skeleton Siege"}

<details><summary>result</summary>

```text
{"out":"dist/skeleton-siege.html"}
```

</details>

**Claude:** I made **Skeleton Siege**, a twin-stick shooter where a little robot holds a castle courtyard against waves of skeletons, and exported it as a web page.

- **Game source:** `games/skeleton-siege.js`
- **Web page:** `dist/skeleton-siege.html` is a single file you can open straight from disk.

**How it plays**
- **Controls:** WASD to move, mouse to aim, click to fire, Shift to dash.
- **Map:** a stone courtyard with walls, corner towers and four gates with torches. Crates, barrels, a well, a market stall and two cannons give you cover.
- **Waves:** there are 5. Skeletons come in through the gates, and each wave has more of them and they move faster. From wave 3 some are big ones with a health bar that take 4 hits; from wave 4 the normal ones take 2.
- **Win and lose:** you win by clearing all 5 waves. You have 6 health and 3 lives, and skeletons sometimes drop hearts that heal you.
- **Score ("Bones"):** goes up with each kill, and big skeletons are worth more.

**Testing:** the final check found no errors or warnings. In the last playtest, bots won 23 of 24 runs: novice 8/8, good 7/8 and expert 8/8, usually in 80–100 seconds.

**Known issues:**
- One "good" bot run (seed 2) stopped making progress partway through and ran out of time. I didn't find the cause.
- Each kill seems to add about 2 points instead of the 1 I set, so something else may also be scoring kills. I didn't track that down; it only affects the score.
- The bots sometimes get briefly stuck on cover near the west wall.

**Changes I made along the way:**
- Firing didn't work at first, so I wrote my own click-to-fire code.
- Invisible barriers now keep the robot inside the courtyard and stop the camera from going inside the south wall.
- Skeletons that get stuck or end up outside the walls are moved back to a gate after a couple of seconds.
- I removed a flag from the courtyard because the bots treated it as a goal and walked to it.

**Tuning:** you can change the number of waves, the wave size, skeleton speed and fire rate with the `g.tune` values at the top of the file. The game is a little easy right now, so raising skeleton speed or wave size would make it harder.

