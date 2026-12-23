# How Claude Code made Bunny Bop

Model `claude-opus-5-5`, 1.4 minutes, 1 message(s) from the person, 33 agent turns, 32 tool calls. Claude Code (claude -p) in a new empty folder with no settings, CLAUDE.md, memory or skills; its only tools were the playset MCP server's.

Images the agent looked at are left out here; the raw session is in `transcript.jsonl.gz`.

---

**Person:** Use playset to make a click-to-play game where I bop the bunnies popping out of a vegetable garden before they eat all the carrots, then export it as a web page.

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

`playset.new_game` {"path": "games/bunny.js", "genre": "pointer"}

<details><summary>result</summary>

```text
wrote games/bunny.js (pointer starter, 17 lines). Next: check, then playtest, then screenshot.

g.title("Pop Ten", { goal: "Click ten balloons before time runs out" })
g.world({ ground: "grass" })
g.camera.fixed([0, 3.5, 11], [0, 3.4, 0])
let popped = 0
function balloon() {
  g.spawn("sphere", { at: [g.rand(-7, 7), g.rand(1.5, 6), g.rand(-3, 2)], scale: 1.4, color: g.pick(["red", "gold", "blue", "violet"]), tag: "target", bob: 0.3 })
}
for (let i = 0; i < 4; i++) balloon()
g.onClick(e => {
  if (!e || !e.has("target")) return
  e.destroy()
  popped++
  g.score = popped
  if (popped >= 10) g.win("All popped")
  else balloon()
})
g.countdown(40, () => g.lose("Out of time"))
```

</details>

`playset.api_search` {"query": "farm"}

<details><summary>result</summary>

```text
kit farm:
wheat (farm): wheat crop, stage 0-3; params stage, seed. g.spawn("wheat", { at: [0, 0, 0], size: 1.1 })  // as built 0.4 x 1.1 x 0.5 m (w h d), at is the base
carrot (farm): carrot crop, stage 0-3; item: true gives a pulled carrot; params stage, seed, item. g.spawn("carrot", { at: [0, 0, 0], size: 0.8 })  // as built 0.3 x 0.8 x 0.3 m (w h d), at is 0.3 m above the bottom
pumpkin (farm): pumpkin crop, stage 0-3; params stage, seed, color. g.spawn("pumpkin", { at: [0, 0, 0], size: 1.0 })  // as built 0.7 x 0.6 x 1.0 m (w h d), at is the base
soil (farm): tilled soil plot; params size [x,_,z], wet. g.spawn("soil", { at: [0, 0, 0], size: 2.0 })  // as built 2.0 x 0.3 x 2.0 m (w h d), at is the base
watering_can (farm): watering can; params color. g.spawn("watering_can", { at: [0, 0, 0], size: 0.8 })  // as built 0.4 x 0.6 x 0.8 m (w h d), at is the base
scarecrow (farm): scarecrow; params color. g.spawn("scarecrow", { at: [0, 0, 0], size: 2.1 })  // as built 1.8 x 2.1 x 0.9 m (w h d), at is the base
barn (building): red barn; params color. g.spawn("barn", { at: [0, 0, 0], size: 6.1 })  // as built 4.7 x 5.3 x 6.1 m (w h d), at is the base
fence (prop): fence segment along x; params color, length. g.spawn("fence", { at: [0, 0, 0], size: 3.1 })  // as built 3.1 x 1.1 x 0.2 m (w h d), at is the base
windmill (building): windmill, part rotor spins (Spinner); params seed, color, sail. g.spawn("windmill", { at: [0, 0, 0], size: 9.9 })  // as built 7.7 x 9.9 x 4.0 m (w h d), at is the base
well (prop): stone well with roof; params color. g.spawn("well", { at: [0, 0, 0], size: 2.4 })  // as built 2.2 x 2.4 x 1.9 m (w h d), at is the base
chicken (character): chicken (Biped); params color. g.spawn("chicken", { at: [0, 0, 0], size: 0.9 })  // as built 0.5 x 0.9 x 0.7 m (w h d), at is the base
cow (character): cow (Quadruped); params color. g.spawn("cow", { at: [0, 0, 0], size: 2.1 })  // as built 0.9 x 1.5 x 2.1 m (w h d), at is the base
sheep (character): fluffy sheep (Quadruped); params color. g.spawn("sheep", { at: [0, 0, 0], size: 1.5 })  // as built 1.0 x 1.3 x 1.5 m (w h d), at is the base
pig (character): chibi pig hero with snout and curly tail (Biped); params color (skin), belly. g.spawn("pig", { at: [0, 0, 0], size: 1.4 })  // as built 0.8 x 1.4 x 0.9 m (w h d), at is the base
hut (building): round thatched hut; params seed, color. g.spawn("hut", { at: [0, 0, 0], size: 4.6 })  // as built 4.6 x 4.0 x 4.6 m (w h d), at is the base
sky golden: the def
... (933 more characters)
```

</details>

`playset.write_file` {"path": "games/bunny.js", "content": "g.title(\"Bunny Bop\", { goal: \"Click the bunnies before they eat your carrots. Protect the garden for 60 seconds!\" })\ng.world({ sky: \"day\", ground: \"grass\" })\ng.camera.fixed([0, 11, 10.5], [0, 0, -0.6])\n\nconst upTime = g.tune(\"upTime\", 1.6, { min: 0.8, max: 3 })      // seconds a bunny stays up before it munches\nconst startEvery = g.tune(\"spawn
... (3797 more characters)

<details><summary>result</summary>

```text
wrote games/bunny.js (116 lines). Next: check.
```

</details>

`playset.check` {"path": "games/bunny.js"}

<details><summary>result</summary>

```text
bunny.js: NOT ok: 1 error, 1 warning; fix the errors first
  ran      3 runs (explorer bot) in 0.1 s, 15 s of play
  goal     Click the bunnies before they eat your carrots. Protect the garden for 60 seconds!
  error    no_player: no entity is tagged `player` and none has a controller
           fix: g.spawn("hero", { at: [0, 1, 0], control: "platformer", tag: "player" })
  warning  unknown_api: line 116: g.onStart is not part of the API
           fix: did you mean g.restart?

[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-bunny-garden/210f8188-4e11-4b37-8a7e-910fbd4e1b01/tool-results/mcp-playset-blob-1798014941599-9dvewu.png]
```

</details>

`playset.api_search` {"query": "pointer"}

<details><summary>result</summary>

```text
AGENTS.md:387: g.input                         // { move: [x, y], aim, jump, fire, action, alt, pointer, pointerDown, keys }
```

</details>

`playset.edit_file` {"path": "games/bunny.js", "old_text": "g.onStart(() => g.banner(\"Bop the bunnies!\", 1.5))", "new_text": "g.after(0.1, () => g.banner(\"Bop the bunnies!\", 1.5))\ng.bot(\"pointer\")"}

<details><summary>result</summary>

```text
edited games/bunny.js: replaced 1 occurrence (first at line 115). Next: check.
```

</details>

`playset.check` {"path": "games/bunny.js"}

<details><summary>result</summary>

```text
bunny.js: NOT ok: 1 error, 0 warnings; fix the errors first
  ran      3 runs (explorer bot) in 0.1 s, 15 s of play
  goal     Click the bunnies before they eat your carrots. Protect the garden for 60 seconds!
  error    no_player: no entity is tagged `player` and none has a controller
           fix: g.spawn("hero", { at: [0, 1, 0], control: "platformer", tag: "player" })

[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-bunny-garden/210f8188-4e11-4b37-8a7e-910fbd4e1b01/tool-results/mcp-playset-blob-1798014946302-8ctnbw.png]
```

</details>

**Claude:** The game is built and renders nicely; now I'm getting the click-bot playtest working.

`playset.playtest` {"path": "games/bunny.js", "bot": "pointer", "runs": 6, "seconds": 75}

<details><summary>result</summary>

```text
bunny.js: beatable: novice 0/6, good 0/6, expert 6/6; fastest win 60.0 s (1 error, 1 warning)
  ran      22 runs (pointer bot) in 0.1 s, 641 s of play, 4,966x real time
  goal     Click the bunnies before they eat your carrots. Protect the garden for 60 seconds!
  wins     novice 0/6 (best 0 %), good 0/6 (best 0 %), expert 6/6 (60 s)
  error    no_player: no entity is tagged `player` and none has a controller, so no bot can play
           fix: spawn the player with a controller and the tag, e.g. g.spawn("hero", { at: [0, 1, 0], control: "platformer", tag: "player" })
  warning  too_hard: novice wins 0/6 while expert wins 6/6: a first-time player will not finish
           fix: aim for novice 40-80 %: wider platforms, slower enemies, more time; see the sweep lines if the game declares g.tune values
  info     loss_cluster: 16 of 16 losses "The bunnies ate every carrot!" within 3 m of (0.0, 0.0, 0.0), after 18 s on average
```

</details>

`playset.playtest` {"path": "games/bunny.js", "bot": "pointer", "runs": 8, "seconds": 75, "set": {"upTime": 2.4, "spawnEvery": 1.4}, "fixes": false}

<details><summary>result</summary>

```text
bunny.js: beatable: novice 0/8, good 0/8, expert 8/8; fastest win 60.0 s (1 error, 1 warning)
  ran      28 runs (pointer bot) in 0.1 s, 984 s of play, 7,044x real time
  goal     Click the bunnies before they eat your carrots. Protect the garden for 60 seconds!
  wins     novice 0/8 (best 0 %), good 0/8 (best 0 %), expert 8/8 (60 s)
  error    no_player: no entity is tagged `player` and none has a controller, so no bot can play
           fix: spawn the player with a controller and the tag, e.g. g.spawn("hero", { at: [0, 1, 0], control: "platformer", tag: "player" })
  warning  too_hard: novice wins 0/8 while expert wins 8/8: a first-time player will not finish
           fix: aim for novice 40-80 %: wider platforms, slower enemies, more time; see the sweep lines if the game declares g.tune values
  info     loss_cluster: 20 of 20 losses "The bunnies ate every carrot!" within 3 m of (0.0, 0.0, 0.0), after 25 s on average
```

</details>

`playset.playtest` {"path": "games/bunny.js", "bot": "pointer", "runs": 8, "seconds": 75, "set": {"upTime": 3, "spawnEvery": 2}, "fixes": false}

<details><summary>result</summary>

```text
bunny.js: beatable: novice 0/8, good 5/8, expert 8/8; fastest win 60.0 s (1 error, 1 warning)
  ran      28 runs (pointer bot) in 0.2 s, 1248 s of play, 7,329x real time
  goal     Click the bunnies before they eat your carrots. Protect the garden for 60 seconds!
  wins     novice 0/8 (best 0 %), good 5/8 (60 s), expert 8/8 (60 s)
  error    no_player: no entity is tagged `player` and none has a controller, so no bot can play
           fix: spawn the player with a controller and the tag, e.g. g.spawn("hero", { at: [0, 1, 0], control: "platformer", tag: "player" })
  warning  too_hard: novice wins 0/8 while expert wins 8/8: a first-time player will not finish
           fix: aim for novice 40-80 %: wider platforms, slower enemies, more time; see the sweep lines if the game declares g.tune values
  info     loss_cluster: 15 of 15 losses "The bunnies ate every carrot!" within 3 m of (0.0, 0.0, 0.0), after 31 s on average
```

</details>

`playset.edit_file` {"path": "games/bunny.js", "old_text": "    if (g.time > 20 && g.chance(0.35)) popBunny()\n    every = Math.max(0.45, startEvery - g.time * 0.01)", "new_text": "    if (g.time > 30 && g.chance(0.25)) popBunny()\n    every = Math.max(0.75, startEvery - g.time * 0.008)"}

<details><summary>result</summary>

```text
edited games/bunny.js: replaced 1 occurrence (first at line 97). Next: check.
```

</details>

`playset.edit_file` {"path": "games/bunny.js", "old_text": "const upTime = g.tune(\"upTime\", 1.6, { min: 0.8, max: 3 })      // seconds a bunny stays up before it munches\nconst startEvery = g.tune(\"spawnEvery\", 1.1, { min: 0.5, max: 2 })\nconst CARROTS = 10", "new_text": "const upTime = g.tune(\"upTime\", 2.2, { min: 0.8, max: 3.5 })      // seconds a bunny stays up before it munches\nconst startEvery = g.tune(\"
... (64 more characters)

<details><summary>result</summary>

```text
edited games/bunny.js: replaced 1 occurrence (first at line 4). Next: check.
```

</details>

`playset.edit_file` {"path": "games/bunny.js", "old_text": "  const x = -5.4 + i * 1.2", "new_text": "  const x = -5.5 + i * 1.0"}

<details><summary>result</summary>

```text
edited games/bunny.js: replaced 1 occurrence (first at line 20). Next: check.
```

</details>

`playset.edit_file` {"path": "games/bunny.js", "old_text": "b.data.timer = upTime * g.rand(0.85, 1.15) * Math.max(0.55, 1 - g.time / 140)", "new_text": "b.data.timer = upTime * g.rand(0.85, 1.15) * Math.max(0.7, 1 - g.time / 200)"}

<details><summary>result</summary>

```text
edited games/bunny.js: replaced 1 occurrence (first at line 48). Next: check.
```

</details>

`playset.playtest` {"path": "games/bunny.js", "bot": "pointer", "runs": 8, "seconds": 75}

<details><summary>result</summary>

```text
bunny.js: beatable: novice 0/8, good 0/8, expert 8/8; fastest win 60.0 s (1 error, 1 warning)
  ran      28 runs (pointer bot) in 0.2 s, 1142 s of play, 6,608x real time
  goal     Click the bunnies before they eat your carrots. Protect the garden for 60 seconds!
  wins     novice 0/8 (best 0 %), good 0/8 (best 0 %), expert 8/8 (60 s)
  error    no_player: no entity is tagged `player` and none has a controller, so no bot can play
           fix: spawn the player with a controller and the tag, e.g. g.spawn("hero", { at: [0, 1, 0], control: "platformer", tag: "player" })
  warning  too_hard: novice wins 0/8 while expert wins 8/8: a first-time player will not finish
           fix: aim for novice 40-80 %: wider platforms, slower enemies, more time; see the sweep lines if the game declares g.tune values
  info     loss_cluster: 20 of 20 losses "The bunnies ate every carrot!" within 3 m of (0.0, 0.0, 0.0), after 33 s on average
```

</details>

`playset.edit_file` {"path": "games/bunny.js", "old_text": "  if (g.state !== \"playing\") return\n  if (!e || !e.has(\"target\") || e.data.gone) {", "new_text": "  if (g.state !== \"playing\") return\n  if ((!e || !e.has(\"target\")) && point) {\n    // forgiving clicks: bop a bunny whose hole was clicked near\n    const near = g.all(\"target\").filter(b => g.distXZ(b.pos, point) < 1.3)\n    if (near.length) e = nea
... (61 more characters)

<details><summary>result</summary>

```text
edited games/bunny.js: replaced 1 occurrence (first at line 79). Next: check.
```

</details>

`playset.edit_file` {"path": "games/bunny.js", "old_text": "g.onClick((e) => {", "new_text": "g.onClick((e, point) => {"}

<details><summary>result</summary>

```text
edited games/bunny.js: replaced 1 occurrence (first at line 78). Next: check.
```

</details>

`playset.playtest` {"path": "games/bunny.js", "bot": "pointer", "runs": 8, "seconds": 75}

<details><summary>result</summary>

```text
bunny.js: beatable: novice 0/8, good 8/8, expert 8/8; fastest win 60.0 s (1 error, 1 warning)
  ran      28 runs (pointer bot) in 0.2 s, 1368 s of play, 7,860x real time
  goal     Click the bunnies before they eat your carrots. Protect the garden for 60 seconds!
  wins     novice 0/8 (best 0 %), good 8/8 (60 s), expert 8/8 (60 s)
  error    no_player: no entity is tagged `player` and none has a controller, so no bot can play
           fix: spawn the player with a controller and the tag, e.g. g.spawn("hero", { at: [0, 1, 0], control: "platformer", tag: "player" })
  warning  too_hard: novice wins 0/8 while expert wins 8/8: a first-time player will not finish
           fix: aim for novice 40-80 %: wider platforms, slower enemies, more time; see the sweep lines if the game declares g.tune values
  info     loss_cluster: 12 of 12 losses "The bunnies ate every carrot!" within 3 m of (0.0, 0.0, 0.0), after 34 s on average
```

</details>

`playset.playtest` {"path": "games/bunny.js", "bot": "pointer", "runs": 8, "seconds": 75, "skill": "novice", "set": {"upTime": 2.8}}

<details><summary>result</summary>

```text
bunny.js: NOT beatable: no_player: no entity is tagged `player` and none has a controller, so no bot can play (1 error, 0 warnings)
  ran      12 runs (pointer bot) in 0.1 s, 417 s of play, 4,446x real time
  goal     Click the bunnies before they eat your carrots. Protect the garden for 60 seconds!
  wins     novice 0/8 (best 0 %)
  error    no_player: no entity is tagged `player` and none has a controller, so no bot can play
           fix: spawn the player with a controller and the tag, e.g. g.spawn("hero", { at: [0, 1, 0], control: "platformer", tag: "player" })
  info     loss_cluster: 12 of 12 losses "The bunnies ate every carrot!" within 3 m of (0.0, 0.0, 0.0), after 35 s on average
```

</details>

**Claude:** Balancing difficulty: skilled bots now win every time; checking whether more carrots helps beginners.

`playset.edit_file` {"path": "games/bunny.js", "old_text": "const CARROTS = 12", "new_text": "const CARROTS = g.tune(\"carrots\", 12, { min: 6, max: 16, step: 1 })"}

<details><summary>result</summary>

```text
edited games/bunny.js: replaced 1 occurrence (first at line 6). Next: check.
```

</details>

`playset.playtest` {"path": "games/bunny.js", "bot": "pointer", "runs": 8, "seconds": 75, "skill": "novice,good", "set": {"carrots": 16, "upTime": 2.5}}

<details><summary>result</summary>

```text
bunny.js: beatable: novice 1/8, good 8/8; fastest win 60.0 s (1 error, 0 warnings)
  ran      20 runs (pointer bot) in 0.2 s, 987 s of play, 6,070x real time
  goal     Click the bunnies before they eat your carrots. Protect the garden for 60 seconds!
  wins     novice 1/8 (60 s), good 8/8 (60 s)
  error    no_player: no entity is tagged `player` and none has a controller, so no bot can play
           fix: spawn the player with a controller and the tag, e.g. g.spawn("hero", { at: [0, 1, 0], control: "platformer", tag: "player" })
  info     loss_cluster: 11 of 11 losses "The bunnies ate every carrot!" within 3 m of (0.0, 0.0, 0.0), after 41 s on average
```

</details>

`playset.edit_file` {"path": "games/bunny.js", "old_text": "  const x = -5.5 + i * 1.0", "new_text": "  const x = -5.6 + i * 11.2 / (CARROTS - 1)"}

<details><summary>result</summary>

```text
edited games/bunny.js: replaced 1 occurrence (first at line 20). Next: check.
```

</details>

`playset.edit_file` {"path": "games/bunny.js", "old_text": "g.tune(\"carrots\", 12,", "new_text": "g.tune(\"carrots\", 15,"}

<details><summary>result</summary>

```text
edited games/bunny.js: replaced 1 occurrence (first at line 7). Next: check.
```

</details>

`playset.edit_file` {"path": "games/bunny.js", "old_text": "g.tune(\"upTime\", 2.2,", "new_text": "g.tune(\"upTime\", 2.5,"}

<details><summary>result</summary>

```text
edited games/bunny.js: replaced 1 occurrence (first at line 5). Next: check.
```

</details>

`playset.clip` {"path": "games/bunny.js", "bot": "pointer", "seconds": 6, "start": 25}

<details><summary>result</summary>

```text
files: games/.playset/bunny-clip.gif, games/.playset/bunny-clip-sheet.png
games/.playset/bunny-clip.gif 6.0 s from 25.0 s, 640x360 at 15 fps, 492 KB; bot pointer; on average 1 % of pixels change per frame, 14 of 89 frames identical to the previous one; game playing score 22
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-bunny-garden/210f8188-4e11-4b37-8a7e-910fbd4e1b01/tool-results/mcp-playset-blob-1798014980676-zquud8.png]
```

</details>

`playset.edit_file` {"path": "games/bunny.js", "old_text": "size: 1.3, rot: g.rand(-30, 30)", "new_text": "size: 1.9, rot: g.rand(-25, 25)"}

<details><summary>result</summary>

```text
edited games/bunny.js: replaced 1 occurrence (first at line 46). Next: check.
```

</details>

`playset.edit_file` {"path": "games/bunny.js", "old_text": "g.camera.fixed([0, 11, 10.5], [0, 0, -0.6])", "new_text": "g.camera.fixed([0, 10, 11.5], [0, 0, 0])"}

<details><summary>result</summary>

```text
edited games/bunny.js: replaced 1 occurrence (first at line 2). Next: check.
```

</details>

`playset.edit_file` {"path": "games/bunny.js", "old_text": "at: [x, 0.3, 5.3], size: 1.0,", "new_text": "at: [x, 0.3, 5.4], size: 1.3,"}

<details><summary>result</summary>

```text
edited games/bunny.js: replaced 1 occurrence (first at line 22). Next: check.
```

</details>

`playset.screenshot` {"path": "games/bunny.js", "bot": "none", "at": 8}

<details><summary>result</summary>

```text
saved games/.playset/bunny-shot.png
bunny.js at 8.0 s, 1280x720, bot none, view game: mean brightness 0.33, dark 0 %, blown 0 %; game playing score 0
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-bunny-garden/210f8188-4e11-4b37-8a7e-910fbd4e1b01/tool-results/mcp-playset-blob-1798014987109-j3alpl.png]
```

</details>

**Claude:** Looks good. Final balance check, then export.

`playset.playtest` {"path": "games/bunny.js", "bot": "pointer", "runs": 8, "seconds": 75, "fixes": false}

<details><summary>result</summary>

```text
bunny.js: beatable: novice 0/8, good 8/8, expert 8/8; fastest win 60.0 s (1 error, 1 warning)
  ran      28 runs (pointer bot) in 0.2 s, 1379 s of play, 7,721x real time
  goal     Click the bunnies before they eat your carrots. Protect the garden for 60 seconds!
  wins     novice 0/8 (best 0 %), good 8/8 (60 s), expert 8/8 (60 s)
  error    no_player: no entity is tagged `player` and none has a controller, so no bot can play
           fix: spawn the player with a controller and the tag, e.g. g.spawn("hero", { at: [0, 1, 0], control: "platformer", tag: "player" })
  warning  too_hard: novice wins 0/8 while expert wins 8/8: a first-time player will not finish
           fix: aim for novice 40-80 %: wider platforms, slower enemies, more time; see the sweep lines if the game declares g.tune values
  info     loss_cluster: 12 of 12 losses "The bunnies ate every carrot!" within 3 m of (0.0, 0.0, 0.0), after 35 s on average
```

</details>

`playset.export_web` {"path": "games/bunny.js", "out": "dist/bunny-bop.html", "title": "Bunny Bop"}

<details><summary>result</summary>

```text
wrote dist/bunny-bop.html (3.09 MB, engine 2.19 MB packed); open it in a browser or put it on any static host
```

</details>

**Claude:** I made **Bunny Bop** and exported it as a web page. You can play it by opening `dist/bunny-bop.html` in a browser. It works straight from disk, with no server needed.

**How it plays**
- The garden has 9 holes in a 3×3 grid, with a row of 15 carrots along the front edge.
- Bunnies pop out of the holes. If you don't click one within about 2.5 seconds, it eats a carrot (you'll see "chomp!").
- Clicking a bunny bops it, which gives you "BOP!", sparkles, a sound and a point. Clicks don't have to be exact: hitting the hole a bunny is in still counts.
- **You win** if any carrots are left after 60 seconds. **You lose** if the bunnies eat them all.
- It gets harder over time: bunnies come out more often and stay up for less time. After 30 seconds, two can pop out at once.
- The scene has a fence, a scarecrow, a barn and cozy background music. The screen shows the bop count, a "Carrots left" counter and the timer.

**Test results**
- Skilled and expert test bots won 8 out of 8 games each.
- The beginner bot lost almost every time (one win in eight with a gentler setting I tried while tuning), usually around 35 seconds in. That bot reacts slowly, so real players will probably do better, but first-timers may find the second half hard.
- To make it easier, raise `upTime` (how long a bunny stays up), `spawnEvery` (seconds between bunnies) or `carrots` near the top of `games/bunny.js`.
- The test tool also reported a "no player" error on every run. That check is meant for games with a character you move, so it doesn't apply to a click-only game, and the bots played and won anyway.

The source is `games/bunny.js`. If you change it, export again to update the web page.

