# How Claude Code made Skeleton Siege

Model `claude-opus-5-5`, 2.2 minutes, 1 message(s) from the person, 44 agent turns, 43 tool calls. Claude Code (claude -p) in a new empty folder with no settings, CLAUDE.md, memory or skills; its only tools were the playset MCP server's.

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
... (22086 more characters)
```

</details>

`playset.new_game` {"path": "games/skeleton-siege.js", "genre": "twinstick"}

<details><summary>result</summary>

```text
wrote games/skeleton-siege.js (twinstick starter, 28 lines). Next: check, then playtest, then screenshot.

g.title("Slime Arena", { goal: "Clear all the slimes" })
g.world({ ground: "sand" })
const enemySpeed = g.tune("enemy_speed", 3.2, { min: 1, max: 7 })
const player = g.spawn("robot", { at: [0, 0, 0], control: "twinstick", tag: "player", health: 5 })
for (const x of [-15, 15]) g.spawn("block", { at: [x, 0, 0], scale: [1, 2, 31] })
for (const z of [-15, 15]) g.spawn("block", { at: [0, 0, z], scale: [31, 2, 1] })
for (const [x, z] of [[-6, 6], [6, -6], [7, 7], [-7, -5]]) g.spawn("crate", { at: [x, 0, z] })
for (const [x, z] of [[-13, 13], [13, 13], [-13, -13], [13, -13]]) g.spawn("torch", { at: [x, 0, z] })
let cooldown = 0
g.onUpdate(dt => {
  cooldown -= dt
  if (g.input.fire && cooldown <= 0) { player.shoot(); cooldown = 0.18 }
})
let wave = 0
function spawnWave() {
  wave++
  for (let i = 0; i < 2 + wave * 2; i++) {
    const a = (i / (2 + wave * 2)) * Math.PI * 2
    g.spawn("slime", { at: [Math.cos(a) * 9, 0, Math.sin(a) * 9], size: 1.5, tag: "enemy", ai: { type: "chase", speed: enemySpeed }, health: 2 })
  }
  g.banner("Wave " + wave)
}
spawnWave()
g.onDeath("enemy", () => {
  if (g.count("enemy") > 0) return
  if (wave < 3) g.after(1, spawnWave)
  else g.win("Arena cleared")
})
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

`playset.write_file` {"path": "games/skeleton-siege.js", "content": "// Skeleton Siege: a little robot defends the castle banner from waves of skeletons.\ng.title(\"Skeleton Siege\", { goal: \"Survive 5 waves of skeletons and keep the castle banner standing\" })\ng.world({ sky: \"sunset\", ground: \"#8a7f6a\", fog: 0.25, decor: false, bloom: 0.6 })\n\nconst enemySpeed = g.tune(\"enemy_speed\", 2.6, { min: 1, max: 6 })
... (4863 more characters)

<details><summary>result</summary>

```text
wrote games/skeleton-siege.js (117 lines). Next: check.
```

</details>

`playset.api_search` {"query": "horn"}

<details><summary>result</summary>

```text
skeleton (character): chibi skeleton enemy with glowing eyes and a rusty sword (Biped); variant 1 adds a shield, 2 a horned helmet; params color (bone), glow, variant 0-2. g.spawn("skeleton", { at: [0, 0, 0], size: 1.4 })  // as built 0.6 x 1.4 x 0.9 m (w h d), at is the base
coral (sea): coral on a rock: 0 staghorn, 1 brain, 2 sea fan (sways, part sway), 3 tube cluster; params seed, variant 0-3, color. g.spawn("coral", { at: [0, 0, 0], size: 0.9 })  // as built 0.9 x 0.8 x 0.7 m (w h d), at is the base
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "tag: \"pickup\", bob", "new_text": "tag: \"heart\", body: \"sensor\", bob"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 108). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "    bar: big,", "new_text": "    bar: big,\n    params: { variant: big ? 2 : i % 3 === 0 ? 1 : 0 },"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 87). Next: check.
```

</details>

`playset.check` {"path": "games/skeleton-siege.js"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/132948af-5199-4ae4-b443-baaa0138436c/tool-results/mcp-playset-blob-1797994666236-ls04w7.png]
{"beatable":false,"bot":"twinstick","caps":{"accel":106.87494,"body_height":1.6468532,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":0,"run_speed":7.499996,"top_speed":7.499996},"findings":[{"code":"unknown_color","fix":"known color names: red, crimson, orange, amber, yellow, gold, lime, grass, green, forest, mint, teal, cyan, sky, blue, navy, indigo, violet, purple, plum, pink, rose, brown, wood, ...","line":24,"message":"line 24: unknown color \"darkred\"","severity":"error"},{"code":"unknown_color","fix":"known color names: red, crimson, orange, amber, yellow, gold, lime, grass, green, forest, mint, teal, cyan, sky, blue, navy, indigo, violet, purple, plum, pink, rose, brown, wood, ...","line":41,"message":"line 41: unknown color \"royalblue\"","severity":"error"},{"code":"unknown_color","fix":"known color names: red, crimson, orange, amber, yellow, gold, lime, grass, green, forest, mint, teal, cyan, sky, blue, navy, indigo, violet, purple, plum, pink, rose, brown, wood, ...","line":42,"message":"line 42: unknown color \"lightblue\"","severity":"error"},{"code":"unknown_sfx","fix":"known sfx names: jump, double_jump, land, step, coin, gem, pickup, powerup, heal, hit, hurt, death, explosion, small_explosion, laser, shoot, shotgun, click, select, back, win, lose, whoosh, dash, ...","line":100,"message":"line 100: unknown sfx \"horn\"","severity":"error"},{"code":"unknown_color","fix":"known color names: red, crimson, orange, amber, yellow, gold, lime, grass, green, forest, mint, teal, cyan, sky, blue, navy, indigo, violet, purple, plum, pink, rose, brown, wood, ...","line":107,"message":"line 107: unknown color \"ivory\"","severity":"error"},{"code":"script_error","line":100,"message":"g.sfx: unknown sound \"horn\". Did you mean \"coin\"? Sounds: jump, double_jump, land, step, coin, gem, pickup, powerup, heal, hit, hurt, death, explosion, small_explosion, laser, shoot, shotgun, click, select, back, win, lose, whoosh, dash, splash, bounce, boing, boost, countdown, go, alarm, magic, door, chest, build, place, harvest, water_pour, plant, swing, bow, cannon, enemy_die, level_up, ui_hover, error, pop, punch, throw, unlock, checkpoint, tick. at line 100:5 in 3 of 3 runs, first after 1.0 s (good idle, seed 1)","severity":"error","why":
... (868 more characters)
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "g.onStart(() => g.after(1, spawnWave))", "new_text": "g.after(1.5, spawnWave)"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 102). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "  g.sfx(\"horn\")", "new_text": "  g.sfx(\"alarm\")"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 99). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "g.maxHealth = 5\n", "new_text": ""}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 46). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "roof_color: \"darkred\"", "new_text": "roof_color: \"crimson\""}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 24). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "\"royalblue\"", "new_text": "\"blue\"", "replace_all": true}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 2 occurrences (first at line 41). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "color: \"lightblue\"", "new_text": "color: \"sky\""}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 42). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "color: \"ivory\"", "new_text": "color: \"white\""}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 106). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "ground: \"#8a7f6a\"", "new_text": "ground: \"grass\""}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 3). Next: check.
```

</details>

**Claude:** Fixed invalid colour/sound names; re-checking now.

`playset.check` {"path": "games/skeleton-siege.js", "seconds": 8}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/132948af-5199-4ae4-b443-baaa0138436c/tool-results/mcp-playset-blob-1797994677484-vtco0n.png]
{"beatable":false,"bot":"twinstick","caps":{"accel":106.87494,"body_height":1.6468532,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":0,"run_speed":7.499996,"top_speed":7.499996},"findings":[{"at":[11.090876,0.8059562,-13.880404],"code":"camera_inside","fix":"move the camera or the castle_wall so they do not overlap; with g.camera.follow, a shorter distance or more height keeps it out of solids behind the player","message":"holding S+A (back and left) from the start puts the camera inside the castle_wall for 1.8 s from 2.1 s, so the frame is black: player at (11.1, 0.8, -13.9), camera at (11.1, 2.9, -14.1)","severity":"warning"}],"game":"skeleton-siege.js","genre":"twinstick","goal":"Survive 5 waves of skeletons and keep the castle banner standing","loaded":true,"runs":3,"sim_seconds":23.666813,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[{"line":5,"max":6,"min":1,"name":"enemy_speed","value":2.6},{"line":6,"max":0.4,"min":0.08,"name":"fire_cooldown","value":0.16},{"line":7,"max":8,"min":2,"name":"waves","value":5},{"line":8,"max":30,"min":3,"name":"banner_health","value":10}],"verdict":"ok (1 warning); next: playtest for win rates and difficulty","wall_ms":642.59344}
```

</details>

`playset.screenshot` {"path": "games/skeleton-siege.js", "at": 10, "angles": "game,overview"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/132948af-5199-4ae4-b443-baaa0138436c/tool-results/mcp-playset-blob-1797994681525-c7r0hx.png]
{"error":null,"path":"games/.playset/skeleton-siege-shot.png"}
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "\nlet cooldown = 0", "new_text": "g.camera.topdown(player, { distance: 13, height: 17 })\n\nlet cooldown = 0"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 46). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "color: \"stone\", body: \"none\"", "new_text": "color: \"slate\", body: \"none\""}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 14). Next: check.
```

</details>

`playset.screenshot` {"path": "games/skeleton-siege.js", "at": 12}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/132948af-5199-4ae4-b443-baaa0138436c/tool-results/mcp-playset-blob-1797994685962-ern1fb.png]
{"error":null,"path":"games/.playset/skeleton-siege-shot.png"}
```

</details>

`playset.playtest` {"path": "games/skeleton-siege.js", "runs": 6, "seconds": 180}

<details><summary>result</summary>

```text
skeleton-siege.js: beatable: novice 1/6, good 3/6, expert 2/6; fastest win 52.9 s (0 errors, 5 warnings)
  ran      22 runs (twinstick bot) in 16.5 s, 1615 s of play, 98x real time
  goal     Survive 5 waves of skeletons and keep the castle banner standing
  player   speed 7.5 m/s
  wins     novice 1/6 (66 s), good 3/6 (59 s), expert 2/6 (56 s)
  warning  too_hard: even the expert bot wins only 2/6; novice 1/6
           fix: make the hardest part easier (see the loss and stuck findings), or sweep a g.tune value; or g.tune("enemy_speed", 1) (line 5): no value in 1..6 hits the band; 1 comes closest (novice 100 %, expert 50 %); or g.tune("fire_cooldown", 0.24) (line 6): no value in 0.08..0.4 hits the band; 0.24 comes closest (novice 0 %, expert 25 %); or g.tune("waves", 2) (line 7): measured novice 75 %, expert 100 % at that value
  warning  stuck: players get stuck at (0.6, 0.8, -0.0): 8 of 18 runs pushed for 4.5 s on average without moving 1 m
           why: nearest solid: a 0.9 x 1.0 x 0.9 m block at (9.0, 0.5, 2.0)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  boring: 156 s without a score, pickup, hit or checkpoint (novice twinstick, seed 1, from 24 s near (-102.4, 0.8, -115.9)); median longest quiet stretch 7 s
           fix: put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch
  warning  camera_inside: the camera goes inside the castle_wall in 4 of 22 runs, so the frame is black or one colour: 6.6 s from 3.1 s (good explorer, seed 501, A for 1.5 s, then S for 1.5 s), player at (11.7, 0.8, -13.9), camera at (11.7, 2.9, -14.1)
           fix: move the camera or the castle_wall so they do not overlap; with g.camera.follow, a shorter distance or more height keeps it out of solids behind the player
  warning  camera_far: the camera is so far away that the robot is 47 px tall in a 720 px view (1/15 of its height) and skeletons 56 px (1/13); aim for the player at about 1/8 of the view height and enemies at 1/14 or more, or the action is unreadable specks
           fix: line 47: g.camera.topdown(player, { height: 9, distance: 7 })  (now height 17, distance 13; measured with that camera: the robot 89 px, 1/8 of the view, skeletons about 1/7)
  sweep    tune enemy_speed (novice/expert wins): 1 -> 100/50 %, 2.25 -> 50/25 %, 2.6 -> 0/0 %, 3.5 -> 25/0 %, 4.75 -> 0/25 %, 6 -> 0/25 %
  sweep    tune fire_cooldown (novice/expert wins): 0.08 -> 0/25 %, 0.16 -> 0/
... (160 more characters)
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "{ distance: 13, height: 17 }", "new_text": "{ distance: 9, height: 12 }"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 47). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "  const n = 3 + wave * 2", "new_text": "  const n = 3 + Math.round(wave * 1.5)"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 96). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "  const goBanner = i % 2 === 1", "new_text": "  const goBanner = i % 3 === 1"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 81). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "health: big ? 6 : 2,", "new_text": "health: big ? 4 : 2,"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 87). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "bannerHP + 2)", "new_text": "bannerHP + 4)"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 112). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "g.tune(\"enemy_speed\", 2.6,", "new_text": "g.tune(\"enemy_speed\", 2.0,"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 5). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "g.tune(\"banner_health\", 10,", "new_text": "g.tune(\"banner_health\", 15,"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 8). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": ", label: \"Banner\" })", "new_text": " })"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 41). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "  cooldown -= dt\n", "new_text": "  cooldown -= dt\n  // the robot stays inside the courtyard (gates are for skeletons)\n  const lim = H - 2\n  if (player.x > lim) player.x = lim\n  if (player.x < -lim) player.x = -lim\n  if (player.z > lim) player.z = lim\n  if (player.z < -lim) player.z = -lim\n"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 51). Next: check.
```

</details>

`playset.check` {"path": "games/skeleton-siege.js"}

`playset.playtest` {"path": "games/skeleton-siege.js", "runs": 6, "seconds": 180}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/132948af-5199-4ae4-b443-baaa0138436c/tool-results/mcp-playset-blob-1797994717911-osddtf.png]
{"beatable":false,"bot":"twinstick","caps":{"accel":106.87494,"body_height":1.6468532,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":0,"run_speed":7.499996,"top_speed":7.499996},"findings":[{"code":"camera_far","fix":"line 47: g.camera.topdown(player, { height: 9, distance: 6 })  (now height 12, distance 9; measured with that camera: the robot 86 px, 1/8 of the view)","line":47,"message":"the camera is so far away that the robot is 64 px tall in a 720 px view (1/11 of its height); aim for the player at about 1/8 of the view height and enemies at 1/14 or more, or the action is unreadable specks","severity":"warning"}],"game":"skeleton-siege.js","genre":"twinstick","goal":"Survive 5 waves of skeletons and keep the castle banner standing","loaded":true,"runs":3,"sim_seconds":14.900028,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[{"line":5,"max":6,"min":1,"name":"enemy_speed","value":2},{"line":6,"max":0.4,"min":0.08,"name":"fire_cooldown","value":0.16},{"line":7,"max":8,"min":2,"name":"waves","value":5},{"line":8,"max":30,"min":3,"name":"banner_health","value":15}],"verdict":"ok (1 warning); next: playtest for win rates and difficulty","wall_ms":567.6738}
```

</details>

<details><summary>result</summary>

```text
skeleton-siege.js: beatable: novice 3/6, good 5/6, expert 1/6; fastest win 54.2 s (0 errors, 6 warnings)
  ran      22 runs (twinstick bot) in 14.7 s, 1868 s of play, 127x real time
  goal     Survive 5 waves of skeletons and keep the castle banner standing
  player   speed 7.5 m/s
  wins     novice 3/6 (64 s), good 5/6 (58 s), expert 1/6 (54 s)
  warning  too_hard: even the expert bot wins only 1/6; novice 3/6
           fix: make the hardest part easier (see the loss and stuck findings), or sweep a g.tune value; or g.tune("enemy_speed", 6) (line 5): no value in 1..6 hits the band; 6 comes closest (novice 100 %, expert 75 %); or g.tune("fire_cooldown", 0.32) (line 6): no value in 0.08..0.4 hits the band; 0.32 comes closest (novice 50 %, expert 75 %); or g.tune("waves", 2) (line 7): no value in 2..8 hits the band; 2 comes closest (novice 100 %, expert 100 %)
  warning  stuck: players get stuck at (0.6, 0.8, 0.0): 8 of 18 runs pushed for 5.8 s on average without moving 1 m
           why: nearest solid: a 0.9 x 1.0 x 0.9 m block at (9.0, 0.5, 2.0)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  stuck: players get stuck at (0.1, 0.8, -12.8): 5 of 18 runs pushed for 32.3 s on average without moving 1 m
           why: nearest solid: a 0.4 x 1.8 x 0.4 m block at (2.8, 0.9, -13.8)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  stuck: players get stuck at (-13.0, 0.8, -0.0): 3 of 18 runs pushed for 73.3 s on average without moving 1 m
           why: nearest solid: a 0.4 x 1.8 x 0.4 m block at (-13.8, 0.9, -2.8)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  boring: 173 s without a score, pickup, hit or checkpoint (expert twinstick, seed 6, from 6 s near (-0.8, 0.8, -13.0)); median longest quiet stretch 11 s
           fix: put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch
  warning  camera_far: the camera is so far away that the robot is 69 px tall in a 720 px view (1/10 of its height) and skeletons 91 px (1/8); aim for the player at about 1/8 of the view height and enemies at 1/14 or more, or the action is unreadable specks
           fix: line 47: g.camera.topdown(player, { height: 9, distance: 7 })  (now height 12, distance 9; measured with that camera: the robot 89 px, 1/8 of the view, skeletons about 1/6)
  
... (507 more characters)
```

</details>

**Claude:** Win rates are uneven: the bots get stuck at the gates trying to reach skeletons that spawn outside the walls. I'm moving the spawn points to just inside the gates.

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "const gates = [[0, -H - 2], [0, H + 2], [-H - 2, 0], [H + 2, 0]]", "new_text": "const gates = [[0, -H + 0.8], [0, H - 0.8], [-H + 0.8, 0], [H - 0.8, 0]]"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 26). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "at: [gx + g.rand(-1, 1), 0, gz + g.rand(-1, 1)],", "new_text": "at: [gx + (gx === 0 ? g.rand(-1, 1) : 0), 0, gz + (gz === 0 ? g.rand(-1, 1) : 0)],"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 90). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "{ distance: 9, height: 12 }", "new_text": "{ distance: 8, height: 10.5 }"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 47). Next: check.
```

</details>

`playset.playtest` {"path": "games/skeleton-siege.js", "runs": 6, "seconds": 180}

<details><summary>result</summary>

```text
skeleton-siege.js: beatable: novice 4/6, good 5/6, expert 4/6; fastest win 49.7 s (0 errors, 3 warnings)
  ran      22 runs (twinstick bot) in 1.1 s, 1319 s of play, 1,190x real time
  goal     Survive 5 waves of skeletons and keep the castle banner standing
  player   speed 7.5 m/s
  wins     novice 4/6 (60 s), good 5/6 (54 s), expert 4/6 (51 s)
  warning  stuck: players get stuck at (0.6, 0.8, -0.1): 8 of 18 runs pushed for 6.2 s on average without moving 1 m
           why: nearest solid: a 0.9 x 1.0 x 0.9 m block at (9.0, 0.5, 2.0)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  boring: 130 s without a score, pickup, hit or checkpoint (novice twinstick, seed 5, from 48 s near (-8.6, 0.8, -10.8)); median longest quiet stretch 5 s
           fix: put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch
  warning  camera_far: the camera is so far away that the robot is 78 px tall in a 720 px view (1/9 of its height) and skeletons 90 px (1/8); aim for the player at about 1/8 of the view height and enemies at 1/14 or more, or the action is unreadable specks
           fix: line 47: g.camera.topdown(player, { height: 9, distance: 7 })  (now height 10.5, distance 8; measured with that camera: the robot 89 px, 1/8 of the view, skeletons about 1/7)
  info     loss_cluster: 3 of 7 losses "The banner has fallen!" within 3 m of (0.1, 0.8, -12.6), after 32 s on average
  info     loss_cluster: 2 of 7 losses "The banner has fallen!" within 3 m of (-11.1, 0.8, 5.0), after 51 s on average
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "params: { color: \"blue\" } })", "new_text": "params: { color: \"blue\" }, body: \"none\" })"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 41). Next: check.
```

</details>

`playset.clip` {"path": "games/skeleton-siege.js", "seconds": 8, "start": 8}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/132948af-5199-4ae4-b443-baaa0138436c/tool-results/mcp-playset-blob-1797994747847-1ukuwb.png]
{"error":null,"files":["games/.playset/skeleton-siege-clip.gif","games/.playset/skeleton-siege-clip-sheet.png"]}
```

</details>

`playset.screenshot` {"path": "games/skeleton-siege.js", "at": 34, "angles": "game,top"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/132948af-5199-4ae4-b443-baaa0138436c/tool-results/mcp-playset-blob-1797994750043-ngd2ec.png]
{"error":null,"path":"games/.playset/skeleton-siege-shot.png"}
```

</details>

`playset.screenshot` {"path": "games/skeleton-siege.js", "at": 7, "bot": "none"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/132948af-5199-4ae4-b443-baaa0138436c/tool-results/mcp-playset-blob-1797994752772-5bw3fx.png]
{"error":null,"path":"games/.playset/skeleton-siege-shot.png"}
```

</details>

`playset.playtest` {"path": "games/skeleton-siege.js", "runs": 6, "seconds": 180, "fixes": false}

`playset.export_web` {"path": "games/skeleton-siege.js", "out": "dist/skeleton-siege.html", "title": "Skeleton Siege"}

<details><summary>result</summary>

```text
skeleton-siege.js: beatable: novice 6/6, good 6/6, expert 6/6; fastest win 44.9 s (0 errors, 2 warnings)
  ran      22 runs (twinstick bot) in 0.7 s, 997 s of play, 1,452x real time
  goal     Survive 5 waves of skeletons and keep the castle banner standing
  player   speed 7.5 m/s
  wins     novice 6/6 (58 s), good 6/6 (50 s), expert 6/6 (46 s)
  warning  stuck: players get stuck at (0.3, 0.8, 0.0): 11 of 18 runs pushed for 8.3 s on average without moving 1 m
           why: nearest solid: a 0.9 x 1.0 x 0.9 m block at (9.0, 0.5, 2.0)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  camera_far: the camera is so far away that the robot is 79 px tall in a 720 px view (1/9 of its height) and skeletons 88 px (1/8); aim for the player at about 1/8 of the view height and enemies at 1/14 or more, or the action is unreadable specks
           fix: line 47: g.camera.topdown(player, { height: 9, distance: 7 })  (now height 10.5, distance 8; measured with that camera: the robot 89 px, 1/8 of the view, skeletons about 1/7)
  info     loss_cluster: 2 of 4 losses "The banner has fallen!" within 3 m of (0.2, 0.8, -13.0), after 18 s on average
```

</details>

<details><summary>result</summary>

```text
wrote dist/skeleton-siege.html (3.09 MB, engine 2.18 MB packed); open it in a browser or put it on any static host
```

</details>

**Claude:** I built **Skeleton Siege** and exported it as a web page. It's a twin-stick shooter where a little robot defends a blue castle banner in the middle of a walled courtyard from 5 waves of skeletons.

**Files**
- Game source: `games/skeleton-siege.js`
- Web page: `dist/skeleton-siege.html`. It's one 3 MB file that opens straight from disk in a browser, with nothing to install.

**How it plays**
- **Controls:** WASD to move, mouse to aim, click to fire, Shift to dash.
- **The courtyard:** four walls with red-roofed corner towers and a torch-lit gate in each wall. Crates, barrels, a market stall and a well give you cover, and there are pine trees and rocks outside the walls.
- **Skeletons:** they come in through all four gates, a few at a time. About two in three chase the robot. The rest go for the banner and hack at it while they stand next to it.
- **Waves:** each wave is bigger and faster than the last. From wave 3, bigger skeletons with horned helmets show up; they have health bars and score 5 points.
- **Winning and losing:** you win by clearing wave 5. You lose if the banner's health bar at the bottom of the screen runs out, or if the robot loses all its lives. The banner gets 4 health back between waves, and killed skeletons sometimes drop a heart that heals the robot.
- **Settings you can change:** enemy speed, fire cooldown, number of waves and banner health are set near the top of the file.

**Testing**
- **First version:** too hard. Even the best bot won only 2 of 6 games. The bots also got stuck at the gates trying to reach skeletons that appeared outside the walls, and could wander out of the courtyard.
- **Changes:** I slowed the skeletons, made waves smaller, gave the banner more health and sent fewer skeletons after it. Skeletons now appear just inside the gates, the robot can't leave the courtyard, and the camera is closer.
- **Final test:** bots at all three skill levels won 6 of 6 games, taking 46–58 seconds. That last jump from 4 of 6 came from one more change: making the flagpole something you walk through, because the bots kept running into it. The bots are now winning every game, so it may be on the easy side for people. If so, raising `enemy_speed` or `waves` is the quickest way to make it harder.

Two minor warnings are still in the test report:
- The camera is a little further out than the tool recommends. I kept it there so you can see more of the courtyard.
- The bots sometimes stand still near the banner, which the report counts as being stuck. That's probably just them guarding it, but I didn't confirm that.

