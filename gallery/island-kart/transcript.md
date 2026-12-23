# How Claude Code made Palm Cove Grand Prix

Model `claude-opus-5-5`, 2.4 minutes, 1 message(s) from the person, 27 agent turns, 26 tool calls. Claude Code (claude -p) in a new empty folder with no settings, CLAUDE.md, memory or skills; its only tools were the playset MCP server's.

Images the agent looked at are left out here; the raw session is in `transcript.jsonl.gz`.

---

**Person:** Use playset to make a kart racing game on a tropical island where I race five rivals over three laps, then export it as a web page.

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

`playset.new_game` {"path": "games/island-kart.js", "genre": "kart"}

<details><summary>result</summary>

```text
wrote games/island-kart.js (kart starter, 5 lines). Next: check, then playtest, then screenshot.

g.title("Pocket Circuit", { goal: "Win the two-lap race" })
g.world({ terrain: "island" })
g.track({ size: 45 })
g.race({ laps: 2, rivals: 3, boosts: 4 })
g.scatter(["palm", "tree", "bush", "rock"], { count: 160 })
```

</details>

`playset.write_file` {"path": "games/island-kart.js", "content": "g.title(\"Palm Cove Grand Prix\", { goal: \"Finish first in the three-lap race around the island\" })\ng.world({ terrain: \"island\", sky: \"day\", water: 0, waterColor: \"#1fb5c9\", bloom: 0.4, saturation: 1.15 })\ng.track({ shape: \"island\", size: 55, width: 11 })\ng.race({ laps: 3, rivals: 5, boosts: 5, music: \"racing\",\n  colors: [\"tomato\", \"g
... (303 more characters)

<details><summary>result</summary>

```text
wrote games/island-kart.js (9 lines). Next: check.
```

</details>

`playset.check` {"path": "games/island-kart.js"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-island-kart/b950a8b1-67b0-4492-84b5-cdb5b3433519/tool-results/mcp-playset-blob-1797993979694-zuu3qt.png]
{"beatable":false,"bot":"racing line","caps":{"accel":12.106194,"body_height":1.2074881,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":12.122506,"run_speed":24,"top_speed":24},"findings":[],"game":"island-kart.js","genre":"kart","goal":"Finish first in the three-lap race around the island","loaded":true,"runs":3,"sim_seconds":15.0000305,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[],"verdict":"ok (0 warnings); next: playtest for win rates and difficulty","wall_ms":1130.5217}
```

</details>

`playset.playtest` {"path": "games/island-kart.js", "runs": 6, "seconds": 240}

`playset.screenshot` {"path": "games/island-kart.js", "at": 8, "angles": "all"}

<details><summary>result</summary>

```text
island-kart.js: beatable: novice 1/6, good 6/6, expert 6/6; fastest win 117.5 s (0 errors, 1 warning)
  ran      18 runs (racing line bot) in 20.8 s, 2206 s of play, 106x real time
  goal     Finish first in the three-lap race around the island
  player   top speed 24.0 m/s, accel 12.1 m/s2, turn radius 12.1 m
  wins     novice 1/6 (126 s), good 6/6 (121 s), expert 6/6 (118 s)
  warning  too_hard: novice wins 1/6 while expert wins 6/6: a first-time player will not finish
           fix: g.race({ ..., grid: 0 }) on line 4: measured novice 50 %, expert 100 % over 4 runs each
  sweep    race g.race (novice/expert wins): skill: [0.7, 0.85] -> 100/100 %, skill: [0.65, 0.8] -> 100/100 %, skill: [0.6, 0.75] -> 100/100 %, grid: 0 -> 50/100 %
```

</details>

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-island-kart/b950a8b1-67b0-4492-84b5-cdb5b3433519/tool-results/mcp-playset-blob-1797994003645-2n0pd8.png]
{"error":null,"path":"games/.playset/island-kart-shot.png"}
```

</details>

`playset.write_file` {"path": "games/island-kart.js", "content": "g.title(\"Palm Cove Grand Prix\", { goal: \"Finish first in the three-lap race around the island\" })\ng.world({ terrain: \"island\", sky: \"day\", waterColor: \"#1fb5c9\", bloom: 0.4, saturation: 1.15 })\ng.track({ shape: \"bean\", size: 55, width: 11, decor: 2 })\ng.race({ laps: 3, rivals: 5, boosts: 5, music: \"racing\", skill: [0.7, 0.85],\n  colors
... (267 more characters)

<details><summary>result</summary>

```text
wrote games/island-kart.js (8 lines). Next: check.
```

</details>

**Claude:** Tuned rival skill and reshaped the track; re-checking now.

`playset.check` {"path": "games/island-kart.js"}

`playset.playtest` {"path": "games/island-kart.js", "runs": 6, "seconds": 240}

`playset.screenshot` {"path": "games/island-kart.js", "at": 20, "angles": "game,overview"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-island-kart/b950a8b1-67b0-4492-84b5-cdb5b3433519/tool-results/mcp-playset-blob-1797994012435-953h1k.png]
{"beatable":false,"bot":"racing line","caps":{"accel":12.106194,"body_height":1.2074881,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":12.122506,"run_speed":24,"top_speed":24},"findings":[],"game":"island-kart.js","genre":"kart","goal":"Finish first in the three-lap race around the island","loaded":true,"runs":3,"sim_seconds":15.0000305,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[],"verdict":"ok (0 warnings); next: playtest for win rates and difficulty","wall_ms":1309.0254}
```

</details>

<details><summary>result</summary>

```text
island-kart.js: NOT beatable: rivals_too_fast: no bot won the race in 18 runs; best finish 2nd of 6 (good script, seed 1) (1 error, 0 warnings)
  ran      18 runs (racing line bot) in 4.6 s, 1205 s of play, 263x real time
  goal     Finish first in the three-lap race around the island
  player   top speed 24.0 m/s, accel 12.1 m/s2, turn radius 12.1 m
  wins     novice 0/6 (best 100 %), good 0/6 (best 100 %), expert 0/6 (best 100 %)
  error    rivals_too_fast: no bot won the race in 18 runs; best finish 2nd of 6 (good script, seed 1)
           why: in 18 of 18 runs the player finished all 3 laps but placed 2nd to 6th of 6; a win needs 1st
           why: the winner takes 61 s on average, the player 64 s (4 % slower)
           why: a rival reaches 34 m/s; the player's top speed is 24 m/s
           fix: give the rivals the player's top speed or less: control: { type: "kart", topSpeed: 24 }
```

</details>

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-island-kart/b950a8b1-67b0-4492-84b5-cdb5b3433519/tool-results/mcp-playset-blob-1797994017945-3mhnas.png]
{"error":null,"path":"games/.playset/island-kart-shot.png"}
```

</details>

`playset.edit_file` {"path": "games/island-kart.js", "old_text": "size: 55, width: 11, decor: 2 })\ng.race({ laps: 3, rivals: 5, boosts: 5, music: \"racing\", skill: [0.7, 0.85],", "new_text": "size: 80, width: 11, decor: 2 })\ng.race({ laps: 3, rivals: 5, boosts: 5, music: \"racing\", skill: [0.55, 0.75],"}

<details><summary>result</summary>

```text
edited games/island-kart.js: replaced 1 occurrence (first at line 3). Next: check.
```

</details>

`playset.playtest` {"path": "games/island-kart.js", "runs": 6, "seconds": 240}

<details><summary>result</summary>

```text
island-kart.js: beatable: novice 6/6, good 6/6, expert 6/6; fastest win 91.7 s (0 errors, 1 warning)
  ran      18 runs (racing line bot) in 16.0 s, 1731 s of play, 108x real time
  goal     Finish first in the three-lap race around the island
  player   top speed 24.0 m/s, accel 12.1 m/s2, turn radius 12.1 m
  wins     novice 6/6 (101 s), good 6/6 (94 s), expert 6/6 (95 s)
  warning  too_easy: every run won, novice included (6/6, median 101 s), and no run took damage or lost: nothing threatens the player
           fix: none of the g.race settings tried reaches novice 40-80 % with expert 75 % or more over 4 runs each; closest g.race({ ..., skill: [0.95, 1] }) on line 4 (novice 0 %, expert 0 %), see the sweep line
  sweep    race g.race (novice/expert wins): skill: [0.9, 0.98] -> 0/0 %, skill: [0.95, 1] -> 0/0 %
```

</details>

**Claude:** Too easy now; trying a middle setting.

`playset.playtest` {"path": "games/island-kart.js", "runs": 6, "seconds": 240, "fixes": false, "set": {"skill_min": 0.7}}

<details><summary>result</summary>

```text
island-kart.js: beatable: novice 6/6, good 6/6, expert 6/6; fastest win 91.7 s (0 errors, 1 warning)
  ran      18 runs (racing line bot) in 8.2 s, 1731 s of play, 211x real time
  goal     Finish first in the three-lap race around the island
  player   top speed 24.0 m/s, accel 12.1 m/s2, turn radius 12.1 m
  wins     novice 6/6 (101 s), good 6/6 (94 s), expert 6/6 (95 s)
  warning  too_easy: every run won, novice included (6/6, median 101 s), and no run took damage or lost: nothing threatens the player
           fix: faster rivals: g.race({ skill: [0.92, 1.0] }), or a tighter track with more corners
```

</details>

`playset.edit_file` {"path": "games/island-kart.js", "old_text": "skill: [0.55, 0.75]", "new_text": "skill: [0.75, 0.9]"}

<details><summary>result</summary>

```text
edited games/island-kart.js: replaced 1 occurrence (first at line 4). Next: check.
```

</details>

`playset.playtest` {"path": "games/island-kart.js", "runs": 6, "seconds": 240, "fixes": false}

<details><summary>result</summary>

```text
island-kart.js: beatable: novice 0/6, good 5/6, expert 6/6; fastest win 91.4 s (0 errors, 1 warning)
  ran      18 runs (racing line bot) in 8.4 s, 1739 s of play, 206x real time
  goal     Finish first in the three-lap race around the island
  player   top speed 24.0 m/s, accel 12.1 m/s2, turn radius 12.1 m
  wins     novice 0/6 (best 100 %), good 5/6 (95 s), expert 6/6 (95 s)
  warning  too_hard: novice wins 0/6 while expert wins 6/6: a first-time player will not finish
           fix: slower rivals for everyone: g.race({ skill: [0.68, 0.82] }) (default 0.76-0.9 of top speed), or let a podium place win: g.race({ win: 3 })
```

</details>

`playset.edit_file` {"path": "games/island-kart.js", "old_text": "skill: [0.75, 0.9]", "new_text": "skill: [0.68, 0.84]"}

<details><summary>result</summary>

```text
edited games/island-kart.js: replaced 1 occurrence (first at line 4). Next: check.
```

</details>

`playset.playtest` {"path": "games/island-kart.js", "runs": 6, "seconds": 240, "fixes": false}

<details><summary>result</summary>

```text
island-kart.js: beatable: novice 1/6, good 6/6, expert 6/6; fastest win 91.6 s (0 errors, 1 warning)
  ran      18 runs (racing line bot) in 8.4 s, 1727 s of play, 207x real time
  goal     Finish first in the three-lap race around the island
  player   top speed 24.0 m/s, accel 12.1 m/s2, turn radius 12.1 m
  wins     novice 1/6 (99 s), good 6/6 (93 s), expert 6/6 (93 s)
  warning  too_hard: novice wins 1/6 while expert wins 6/6: a first-time player will not finish
           fix: slower rivals for everyone: g.race({ skill: [0.68, 0.82] }) (default 0.76-0.9 of top speed), or let a podium place win: g.race({ win: 3 })
```

</details>

`playset.edit_file` {"path": "games/island-kart.js", "old_text": "skill: [0.68, 0.84]", "new_text": "skill: [0.62, 0.8]"}

<details><summary>result</summary>

```text
edited games/island-kart.js: replaced 1 occurrence (first at line 4). Next: check.
```

</details>

`playset.playtest` {"path": "games/island-kart.js", "runs": 8, "seconds": 240, "fixes": false}

<details><summary>result</summary>

```text
island-kart.js: beatable: novice 7/8, good 8/8, expert 8/8; fastest win 91.2 s (0 errors, 0 warnings)
  ran      24 runs (racing line bot) in 9.4 s, 2294 s of play, 244x real time
  goal     Finish first in the three-lap race around the island
  player   top speed 24.0 m/s, accel 12.1 m/s2, turn radius 12.1 m
  wins     novice 7/8 (98 s), good 8/8 (93 s), expert 8/8 (95 s)
```

</details>

**Claude:** No warnings at this setting. Recording a clip to check the look before exporting.

`playset.clip` {"path": "games/island-kart.js", "seconds": 8, "start": 4}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-island-kart/b950a8b1-67b0-4492-84b5-cdb5b3433519/tool-results/mcp-playset-blob-1797994089086-pmwyud.png]
{"error":null,"files":["games/.playset/island-kart-clip.gif","games/.playset/island-kart-clip-sheet.png"]}
```

</details>

`playset.api_search` {"query": "kart"}

<details><summary>result</summary>

```text
kart (vehicle): go-kart with driver (Vehicle); params color, driver. g.spawn("kart", { at: [0, 0, 0], size: 2.2 })  // as built 1.4 x 1.2 x 2.2 m (w h d), at is the base
kit race:
car (vehicle): rounded hatchback car (Vehicle); params color. g.spawn("car", { at: [0, 0, 0], size: 3.1 })  // as built 1.7 x 1.5 x 3.1 m (w h d), at is the base
truck (vehicle): pickup truck (Vehicle); params color. g.spawn("truck", { at: [0, 0, 0], size: 4.2 })  // as built 2.1 x 2.1 x 4.2 m (w h d), at is the base
checkpoint (prop): checkpoint / start-finish arch; params color, width. g.spawn("checkpoint", { at: [0, 0, 0], size: 8.7 })  // as built 8.7 x 4.6 x 0.7 m (w h d), at is the base
traffic_cone (prop): traffic cone; params color. g.spawn("traffic_cone", { at: [0, 0, 0], size: 0.8 })  // as built 0.5 x 0.8 x 0.5 m (w h d), at is the base
tyres (prop): stack of tyres; params color, count. g.spawn("tyres", { at: [0, 0, 0], size: 0.9 })  // as built 0.9 x 0.8 x 0.9 m (w h d), at is the base
flag (prop): goal flag on a pole, cloth sways; params color, height. g.spawn("flag", { at: [0, 0, 0], size: 3.1 })  // as built 1.5 x 3.1 x 0.6 m (w h d), at is the base
ramp (primitive): wedge rising toward -z; params size [width,height,length], color. g.spawn("ramp", { at: [0, 0, 0], size: 3.0 })  // as built 2.0 x 1.0 x 3.0 m (w h d), at is the base
sky day: clear blue sky, high white sun, light haze. g.world({ sky: "day" })
sky sunset: orange horizon under a violet-blue sky, low sun from the side. g.world({ sky: "sunset" })
music racing: driving minor-key loop, 150 bpm: races and chases. g.music("racing")
sfx countdown: countdown beep before a start. g.sfx("countdown")
sfx go: start signal after the countdown. g.sfx("go")
sfx boost: engine boost surge. g.sfx("boost")
sfx whoosh: fast air swoosh: dashes, boost pads, passing objects. g.sfx("whoosh")
sfx hit: punchy impact when something is struck. g.sfx("hit")
fx drift_sparks: kart drift sparks from the rear wheels (per step). g.fx("drift_sparks", pos)
fx boost_flame: exhaust flame while boosting (per step). g.fx("boost_flame", pos)
fx speed_lines: radial speed streaks at the camera (per step). g.fx("speed_lines", pos)
fx exhaust: idle exhaust puffs. g.fx("exhaust", pos)
fx dirt: dirt spray off the track edge. g.fx("dirt", pos)
fx skid: tyre smoke from skidding (continuous). g.fx("skid", pos)
fx spark: metal sparks: scraping, hits on armour. g.fx("spark", pos)
controllers: kart
AGENTS.md:107: - vehicles `kart`, `car`, `truck`, `boat`,
... (1106 more characters)
```

</details>

**Claude:** The rival karts all look red, so I'll set their colours directly.

`playset.edit_file` {"path": "games/island-kart.js", "old_text": "g.race({ laps: 3, rivals: 5, boosts: 5, music: \"racing\", skill: [0.62, 0.8],\n  colors: [\"tomato\", \"gold\", \"mediumorchid\", \"deepskyblue\", \"limegreen\"] })", "new_text": "const colors = [\"orange\", \"gold\", \"mediumorchid\", \"deepskyblue\", \"limegreen\"]\nconst race = g.race({ laps: 3, rivals: 5, boosts: 5, music: \"racing\", skill: [0.62
... (98 more characters)

<details><summary>result</summary>

```text
edited games/island-kart.js: replaced 1 occurrence (first at line 3). Next: check.
```

</details>

`playset.screenshot` {"path": "games/island-kart.js", "at": 5}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-island-kart/b950a8b1-67b0-4492-84b5-cdb5b3433519/tool-results/mcp-playset-blob-1797994095968-pdc2el.png]
{"error":null,"path":"games/.playset/island-kart-shot.png"}
```

</details>

**Claude:** Each rival now has its own colour. One last check and playtest, then the export.

`playset.check` {"path": "games/island-kart.js"}

`playset.playtest` {"path": "games/island-kart.js", "runs": 8, "seconds": 240, "fixes": false}

`playset.export_web` {"path": "games/island-kart.js", "out": "dist/island-kart.html", "title": "Palm Cove Grand Prix"}

<details><summary>result</summary>

```text
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-island-kart/b950a8b1-67b0-4492-84b5-cdb5b3433519/tool-results/mcp-playset-blob-1797994099313-0imb0f.png]
{"beatable":false,"bot":"racing line","caps":{"accel":12.106194,"body_height":1.2074881,"gravity":20,"jump_gap":0,"jump_height":0,"measured":true,"min_turn_radius":12.122506,"run_speed":24,"top_speed":24},"findings":[],"game":"island-kart.js","genre":"kart","goal":"Finish first in the three-lap race around the island","loaded":true,"runs":3,"sim_seconds":15.0000305,"skills":[],"speedup":0,"step_us":0,"sweeps":[],"tunables":[],"verdict":"ok (0 warnings); next: playtest for win rates and difficulty","wall_ms":1625.7296}
```

</details>

<details><summary>result</summary>

```text
island-kart.js: beatable: novice 7/8, good 8/8, expert 8/8; fastest win 91.2 s (0 errors, 0 warnings)
  ran      24 runs (racing line bot) in 9.1 s, 2294 s of play, 251x real time
  goal     Finish first in the three-lap race around the island
  player   top speed 24.0 m/s, accel 12.1 m/s2, turn radius 12.1 m
  wins     novice 7/8 (98 s), good 8/8 (93 s), expert 8/8 (95 s)
```

</details>

<details><summary>result</summary>

```text
wrote dist/island-kart.html (3.09 MB, engine 2.18 MB packed); open it in a browser or put it on any static host
```

</details>

**Claude:** I've built **Palm Cove Grand Prix**, a kart race on a tropical island where you race five rivals over three laps. It's exported as a single web page you can open from disk: **`dist/island-kart.html`** (3.1 MB).

**What's in it**
- A bean-shaped circuit across a grassy island with sandy beaches, surrounded by turquoise sea under a sunny sky.
- Five computer-driven rival karts in orange, gold, purple, sky blue and lime green. You're the crimson kart and start at the back of the grid.
- Five glowing boost pads, drifting for a speed boost, racing music, and a 3-2-1 countdown.
- An on-screen display for lap, lap time, position and speed. You win only if you finish 1st; any other place ends in a loss card.
- About 400 palms, bushes, flowers and rocks across the island, plus two beach huts.

**Controls:** W/S to accelerate and brake, A/D to steer, and hold Shift to drift, then let go for a boost.

**Testing:** in the final playtest (24 runs), beginner-level bots won 7 of 8 races and skilled bots won all 8. A race takes about 1.5 minutes. The tool gave no warnings at this setting.

**Changes along the way:**
- **Difficulty.** I tried several rival speed settings. One was unwinnable: rivals reached 34 m/s on the boost pads against your 24. Another was so easy every run won. A slightly stiffer one let beginner bots win only 0–1 of 6. The final setting, `skill: [0.62, 0.8]`, leans a little easy.
- **Track size.** I made the track bigger so laps last longer.
- **Kart colours.** The race's colour option didn't visibly change the karts in the screenshots, so I set each rival's colour directly after the race is created.

The game source is `games/island-kart.js`. To make the rivals tougher, raise the `skill` range on line 4.

