# How Claude Code made Bunny Bop

Model `claude-opus-5-5`, 1.2 minutes, 1 message(s) from the person, 27 agent turns, 26 tool calls. Claude Code (claude -p) in a new empty folder with no settings, CLAUDE.md, memory or skills; its only tools were the playset MCP server's.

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
... (23274 more characters)
```

</details>

`playset.new_game` {"path": "bunny_bop.js", "genre": "pointer"}

<details><summary>result</summary>

```text
wrote bunny_bop.js (pointer starter, 17 lines). Next: check, then playtest, then screenshot.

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

`playset.api_search` {"query": "pointer"}

<details><summary>result</summary>

```text
AGENTS.md:392: g.input                         // { move: [x, y], aim, jump, fire, action, alt, pointer, pointerDown, keys }
```

</details>

`playset.write_file` {"path": "bunny_bop.js", "content": "g.title(\"Bunny Bop\", {\n  goal: \"Bop 30 bunnies before they eat all the carrots\",\n  controls: \"Click bunny bop it\",\n})\ng.world({ sky: \"golden\", ground: \"grass\", decor: false })\ng.camera.fixed([0, 13, 13], [0, 0, 0.5])\n\nconst GOAL = g.tune(\"goal\", 30, { min: 15, max: 50 })\nconst stay = g.tune(\"stay\", 1.7, { min: 0.8, max: 3 })        // seco
... (3963 more characters)

<details><summary>result</summary>

```text
wrote bunny_bop.js (111 lines). Next: check.
```

</details>

`playset.check` {"path": "bunny_bop.js"}

<details><summary>result</summary>

```text
bunny_bop.js: ok (0 warnings); next: playtest for win rates and difficulty
  ran      3 runs (pointer bot) in 0.1 s, 18 s of play
  goal     Bop 30 bunnies before they eat all the carrots

[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-bunny-garden/e98b9382-1690-4a21-9d60-c7a577f1f18d/tool-results/mcp-playset-blob-1798046757176-gq23fd.png]
```

</details>

`playset.edit_file` {"path": "bunny_bop.js", "old_text": "g.camera.fixed([0, 13, 13], [0, 0, 0.5])", "new_text": "g.camera.fixed([0, 12, 11], [0, 0, 0.8])"}

<details><summary>result</summary>

```text
edited bunny_bop.js: replaced 1 occurrence (first at line 5). Next: check.
```

</details>

`playset.edit_file` {"path": "bunny_bop.js", "old_text": "size: 1.0, params: { stage: 3 }", "new_text": "size: 1.5, params: { stage: 3 }"}

<details><summary>result</summary>

```text
edited bunny_bop.js: replaced 1 occurrence (first at line 21). Next: check.
```

</details>

`playset.playtest` {"path": "bunny_bop.js"}

<details><summary>result</summary>

```text
bunny_bop.js: beatable: novice 0/8, good 0/8, expert 8/8; fastest win 24.7 s (1 error, 1 warning)
  ran      28 runs (pointer bot) in 0.2 s, 676 s of play, 4,239x real time
  goal     Bop 30 bunnies before they eat all the carrots
  wins     novice 0/8 (best 0 %), good 0/8 (best 0 %), expert 8/8 (26 s)
  error    script_error: entity: that entity was destroyed. Check e.alive before using an entity you kept. at line 70:13 in 2 of 28 runs, first after 33.0 s (good pointer, seed 4)
           why: line 70: g.popup(c.pos, "Chomp!", "orange")
           fix: keep entities you destroy out of later code, or check e.alive first.
  warning  too_hard: novice wins 0/8 while expert wins 8/8: a first-time player will not finish
           fix: aim for novice 40-80 %: targets that stay up longer, fewer at once, bigger click areas or more time; see the sweep lines if the game declares g.tune values
  info     loss_cluster: 18 of 18 losses "The bunnies ate every carrot!" within 3 m of (0.0, 0.0, 0.0), after 23 s on average
```

</details>

**Claude:** The game works; the expert bot wins but novices don't, and there's one crash from a race condition. Fixing both, then retesting easier tuning.

`playset.edit_file` {"path": "bunny_bop.js", "old_text": "    if (!b.alive) { c.data.taken = false; return }", "new_text": "    if (!b.alive || b.data.bopped) { if (c.alive) c.data.taken = false; return }\n    if (!c.alive) return"}

<details><summary>result</summary>

```text
edited bunny_bop.js: replaced 1 occurrence (first at line 67). Next: check.
```

</details>

`playset.edit_file` {"path": "bunny_bop.js", "old_text": "  e.untag(\"target\")\n  if (!e.data.eating)", "new_text": "  e.untag(\"target\")\n  e.data.bopped = true\n  if (!e.data.eating)"}

<details><summary>result</summary>

```text
edited bunny_bop.js: replaced 1 occurrence (first at line 84). Next: check.
```

</details>

`playset.edit_file` {"path": "bunny_bop.js", "old_text": "  if (!b.alive || g.state !== \"playing\") return\n  const list", "new_text": "  if (!b.alive || b.data.bopped || g.state !== \"playing\") return\n  const list"}

<details><summary>result</summary>

```text
edited bunny_bop.js: replaced 1 occurrence (first at line 56). Next: check.
```

</details>

`playset.playtest` {"path": "bunny_bop.js", "set": {"stay": 2.4, "every": 1.7, "goal": 25}}

<details><summary>result</summary>

```text
bunny_bop.js: beatable: novice 0/8, good 3/8, expert 8/8; fastest win 30.5 s (0 errors, 1 warning)
  ran      28 runs (pointer bot) in 0.2 s, 922 s of play, 4,627x real time
  goal     Bop 30 bunnies before they eat all the carrots
  wins     novice 0/8 (best 0 %), good 3/8 (44 s), expert 8/8 (32 s)
  warning  too_hard: novice wins 0/8 while expert wins 8/8: a first-time player will not finish
           fix: aim for novice 40-80 %: targets that stay up longer, fewer at once, bigger click areas or more time; see the sweep lines if the game declares g.tune values
  info     loss_cluster: 17 of 17 losses "The bunnies ate every carrot!" within 3 m of (0.0, 0.0, 0.0), after 31 s on average
```

</details>

`playset.edit_file` {"path": "bunny_bop.js", "old_text": "    if (bopped > 10 && g.chance(0.3)) g.after(0.25, popBunny)\n    timer = Math.max(0.55, every - bopped * 0.025)", "new_text": "    if (bopped > 15 && g.chance(0.2)) g.after(0.25, popBunny)\n    timer = Math.max(0.9, every - bopped * 0.02)"}

<details><summary>result</summary>

```text
edited bunny_bop.js: replaced 1 occurrence (first at line 106). Next: check.
```

</details>

`playset.edit_file` {"path": "bunny_bop.js", "old_text": "Math.max(0.8, stay - bopped * 0.025)", "new_text": "Math.max(1.2, stay - bopped * 0.02)"}

<details><summary>result</summary>

```text
edited bunny_bop.js: replaced 1 occurrence (first at line 52). Next: check.
```

</details>

`playset.playtest` {"path": "bunny_bop.js", "set": {"stay": 2.4, "every": 1.7, "goal": 25}}

<details><summary>result</summary>

```text
bunny_bop.js: beatable: novice 0/8, good 6/8, expert 8/8; fastest win 34.6 s (0 errors, 1 warning)
  ran      28 runs (pointer bot) in 0.2 s, 958 s of play, 4,832x real time
  goal     Bop 30 bunnies before they eat all the carrots
  wins     novice 0/8 (best 0 %), good 6/8 (44 s), expert 8/8 (36 s)
  warning  too_hard: novice wins 0/8 while expert wins 8/8: a first-time player will not finish
           fix: aim for novice 40-80 %: targets that stay up longer, fewer at once, bigger click areas or more time; see the sweep lines if the game declares g.tune values
  info     loss_cluster: 14 of 14 losses "The bunnies ate every carrot!" within 3 m of (0.0, 0.0, 0.0), after 29 s on average
```

</details>

`playset.playtest` {"path": "bunny_bop.js", "set": {"stay": 3, "every": 2.2, "goal": 20}, "skill": "novice"}

<details><summary>result</summary>

```text
bunny_bop.js: NOT beatable (0 errors, 1 warning)
  ran      12 runs (pointer bot) in 0.1 s, 395 s of play, 4,058x real time
  goal     Bop 30 bunnies before they eat all the carrots
  wins     novice 0/8 (best 0 %)
  warning  boring: 26 s without a score, pickup, hit or checkpoint (novice pointer, seed 8, from 6 s near (0.0, 0.0, 0.0)); median longest quiet stretch 20 s
           fix: put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch
  info     loss_cluster: 12 of 12 losses "The bunnies ate every carrot!" within 3 m of (0.0, 0.0, 0.0), after 33 s on average
```

</details>

`playset.edit_file` {"path": "bunny_bop.js", "old_text": "g.onClick((e) => {\n  if (!e || !e.alive || !e.has(\"target\")) { g.sfx(\"click\", { volume: 0.3 }); return }", "new_text": "g.onClick((e, point) => {\n  // forgiving mallet: a click near a bunny still bops it\n  if ((!e || !e.alive || !e.has(\"target\")) && point) {\n    const n = g.nearest(\"target\", point)\n    if (n && g.distXZ(n.pos, point) < 1.6) e = n\
... (97 more characters)

<details><summary>result</summary>

```text
edited bunny_bop.js: replaced 1 occurrence (first at line 82). Next: check.
```

</details>

`playset.playtest` {"path": "bunny_bop.js", "set": {"stay": 2.4, "every": 1.7, "goal": 25}}

<details><summary>result</summary>

```text
bunny_bop.js: beatable: novice 5/8, good 8/8, expert 8/8; fastest win 34.4 s (0 errors, 0 warnings)
  ran      28 runs (pointer bot) in 0.2 s, 1033 s of play, 4,980x real time
  goal     Bop 30 bunnies before they eat all the carrots
  wins     novice 5/8 (42 s), good 8/8 (36 s), expert 8/8 (36 s)
  info     loss_cluster: 7 of 7 losses "The bunnies ate every carrot!" within 3 m of (0.0, 0.0, 0.0), after 35 s on average
```

</details>

**Claude:** Novice 5/8 — a good balance. Baking those values into the file.

`playset.edit_file` {"path": "bunny_bop.js", "old_text": "const GOAL = g.tune(\"goal\", 30, { min: 15, max: 50 })\nconst stay = g.tune(\"stay\", 1.7, { min: 0.8, max: 3 })        // seconds a bunny waits before going for a carrot\nconst every = g.tune(\"every\", 1.3, ", "new_text": "const GOAL = g.tune(\"goal\", 25, { min: 15, max: 50 })\nconst stay = g.tune(\"stay\", 2.4, { min: 0.8, max: 3 })        // seconds a bu
... (76 more characters)

<details><summary>result</summary>

```text
edited bunny_bop.js: replaced 1 occurrence (first at line 7). Next: check.
```

</details>

`playset.edit_file` {"path": "bunny_bop.js", "old_text": "  goal: \"Bop 30 bunnies", "new_text": "  goal: \"Bop 25 bunnies"}

<details><summary>result</summary>

```text
edited bunny_bop.js: replaced 1 occurrence (first at line 1). Next: check.
```

</details>

`playset.check` {"path": "bunny_bop.js"}

<details><summary>result</summary>

```text
bunny_bop.js: ok (0 warnings); next: playtest for win rates and difficulty
  ran      3 runs (pointer bot) in 0.1 s, 18 s of play
  goal     Bop 25 bunnies before they eat all the carrots

[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-bunny-garden/e98b9382-1690-4a21-9d60-c7a577f1f18d/tool-results/mcp-playset-blob-1798046785435-ba63lq.png]
```

</details>

`playset.playtest` {"path": "bunny_bop.js", "fixes": false}

<details><summary>result</summary>

```text
bunny_bop.js: beatable: novice 5/8, good 8/8, expert 8/8; fastest win 34.4 s (0 errors, 0 warnings)
  ran      28 runs (pointer bot) in 0.2 s, 1033 s of play, 4,855x real time
  goal     Bop 25 bunnies before they eat all the carrots
  wins     novice 5/8 (42 s), good 8/8 (36 s), expert 8/8 (36 s)
  info     loss_cluster: 7 of 7 losses "The bunnies ate every carrot!" within 3 m of (0.0, 0.0, 0.0), after 35 s on average
```

</details>

`playset.clip` {"path": "bunny_bop.js", "seconds": 8, "start": 4}

<details><summary>result</summary>

```text
files: .playset/bunny_bop-clip.gif, .playset/bunny_bop-clip-sheet.png
.playset/bunny_bop-clip.gif 8.0 s from 4.0 s, 640x360 at 15 fps, 433 KB; bot pointer; on average 0 % of pixels change per frame, 63 of 119 frames identical to the previous one; game playing score 7
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-bunny-garden/e98b9382-1690-4a21-9d60-c7a577f1f18d/tool-results/mcp-playset-blob-1798046787204-x761mx.png]
```

</details>

`playset.screenshot` {"path": "bunny_bop.js", "bot": "none", "at": 5}

<details><summary>result</summary>

```text
saved .playset/bunny_bop-shot.png
bunny_bop.js at 5.0 s, 1280x720, bot none, view game: mean brightness 0.35, dark 0 %, blown 0 %; game playing score 0
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-bunny-garden/e98b9382-1690-4a21-9d60-c7a577f1f18d/tool-results/mcp-playset-blob-1798046789467-pjp8f3.png]
```

</details>

**Claude:** Looks right: bunnies pop up, hop to a carrot and chomp it. Exporting.

`playset.export_web` {"path": "bunny_bop.js", "out": "dist/bunny_bop.html", "title": "Bunny Bop"}

<details><summary>result</summary>

```text
wrote dist/bunny_bop.html (3.25 MB, engine 2.30 MB packed); open it in a browser or put it on any static host
```

</details>

**Claude:** I made **Bunny Bop**, a click-to-play game, and exported it as a web page. Open `dist/bunny_bop.html` in a browser; it runs straight from the file with no server needed.

**How it plays**
- The garden has 9 burrows in tilled soil, with 12 carrots planted between them, a fence around it and a scarecrow, barn and windmill behind.
- Bunnies pop up from random burrows. Click one to bop it, with a hit sound, sparkles and a "Bop!" popup.
- A bunny you miss waits about 2.4 seconds, then hops to the nearest carrot. You can still bop it on the way and save the carrot. If it gets there, it eats the carrot with a "Chomp!" and a small screen shake.
- Bop 25 bunnies to win. You lose if every carrot gets eaten. The game gets faster as your score goes up, and after 15 bops two bunnies sometimes pop up at once.
- Clicks are forgiving: a click that lands near a bunny still counts. Without this, the slowest test bot never won a single game.
- The top right shows how many carrots are left and the goal.

**Testing**
- The automatic check found no errors.
- In the last round of bot playtests, the beginner-level bot won 5 of 8 games, and the medium and expert bots won all 8. A game takes about 35–45 seconds.
- I fixed one crash: if two bunnies went for the same carrot, the second one could try to eat a carrot that was already gone.
- I watched a screenshot and a recorded clip to confirm the bunnies pop up, hop and chomp as intended.

The source is `bunny_bop.js`. To change the difficulty, edit `goal` (bops needed), `stay` (how long a bunny waits before going for a carrot) and `every` (time between bunnies) at the top of the file, then export again.

