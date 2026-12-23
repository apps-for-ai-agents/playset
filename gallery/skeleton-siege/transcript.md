# How Claude Code made Skeleton Siege

Model `claude-opus-5-5`, 7.3 minutes, 1 message(s) from the person, 59 agent turns, 58 tool calls. Claude Code (claude -p) in a new empty folder with no settings, CLAUDE.md, memory or skills; its only tools were the playset MCP server's.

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
... (23274 more characters)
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
... (224 more characters)
```

</details>

`playset.write_file` {"path": "games/skeleton-siege.js", "content": "g.title(\"Skeleton Siege\", {\n  goal: \"Defend the castle courtyard: survive 5 waves of skeletons\",\n  controls: \"WASD move, Mouse aim, Click fire, Shift dash\",\n})\ng.world({ sky: \"sunset\", ground: \"#7d8a5a\", decor: false, bloom: 0.6 })\n\nconst enemySpeed = g.tune(\"enemy_speed\", 3.0, { min: 1, max: 6 })\nconst waves = g.tune(\"waves\", 5,
... (3513 more characters)

<details><summary>result</summary>

```text
wrote games/skeleton-siege.js (97 lines). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "  for (let i = 0; i < n; i++) {\n    g.after(i * 0.6, () => {\n      if (g.state !== \"playing\") return", "new_text": "  pending = n\n  for (let i = 0; i < n; i++) {\n    g.after(i * 0.6, () => {\n      pending--\n      if (g.state !== \"playing\") return"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 62). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "  if (g.count(\"enemy\") > 0 || spawning) return\n  const total = 3 + wave * 2\n  // wait for every skeleton of this wave to have spawned\n  if", "new_text": "  // wait for every skeleton of this wave to have spawned\n  if (g.count(\"enemy\") > 0 || spawning || pending > 0) return\n  if"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 86). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "let wave = 0\nfunction", "new_text": "let wave = 0\nlet pending = 0\nfunction"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 56). Next: check.
```

</details>

`playset.check` {"path": "games/skeleton-siege.js"}

<details><summary>result</summary>

```text
skeleton-siege.js: NOT ok: 2 errors, 0 warnings; fix the errors first
  ran      3 runs (twinstick bot) in 0.4 s, 7 s of play
  goal     Defend the castle courtyard: survive 5 waves of skeletons
  player   speed 7.5 m/s
  error    unknown_sfx: line 63: unknown sfx "horn"
           fix: known sfx names: jump, double_jump, land, step, coin, gem, pickup, powerup, heal, hit, hurt, death, explosion, small_explosion, laser, shoot, shotgun, click, select, back, win, lose, whoosh, dash, ...
  error    script_error: g.sfx: unknown sound "horn". Did you mean "coin"? Sounds: jump, double_jump, land, step, coin, gem, pickup, powerup, heal, hit, hurt, death, explosion, small_explosion, laser, shoot, shotgun, click, select, back, win, lose, whoosh, dash, splash, bounce, boing, boost, countdown, go, alarm, magic, door, chest, build, place, harvest, water_pour, plant, swing, bow, cannon, enemy_die, level_up, ui_hover, error, pop, punch, throw, unlock, checkpoint, tick. at line 63:5 in 3 of 3 runs, first after 2.5 s (good idle, seed 1)
           why: line 63: g.sfx("horn")

[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/ec7377ec-fa18-48a6-bb78-5e4940825a77/tool-results/mcp-playset-blob-1798047490512-doo2wx.png]
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "g.sfx(\"horn\")", "new_text": "g.sfx(\"alarm\", { volume: 0.5 })"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 63). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "at: [0, 0, -8], params", "new_text": "at: [0, 0, -12], params"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 37). Next: check.
```

</details>

`playset.check` {"path": "games/skeleton-siege.js"}

<details><summary>result</summary>

```text
skeleton-siege.js: ok (0 warnings); next: playtest for win rates and difficulty
  ran      3 runs (twinstick bot) in 0.6 s, 18 s of play
  goal     Defend the castle courtyard: survive 5 waves of skeletons
  player   speed 7.5 m/s

[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/ec7377ec-fa18-48a6-bb78-5e4940825a77/tool-results/mcp-playset-blob-1798047494859-dzlo5t.png]
```

</details>

**Claude:** The game passes check with no errors, so I'm running the bot playtests now. I'm also taking out the flag, which kept getting in the camera's way.

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "g.spawn(\"flag\", { at: [0, 0, -12], params: { color: \"royalblue\" } })\n", "new_text": ""}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 36). Next: check.
```

</details>

`playset.playtest` {"path": "games/skeleton-siege.js", "runs": 8, "seconds": 180}

<details><summary>result</summary>

```text
skeleton-siege.js: NOT beatable: unbeatable: no bot won in 24 runs; best progress 0 % (expert twinstick, seed 8) at (0.0, 0.0, 0.0) (1 error, 3 warnings)
  ran      28 runs (twinstick bot) in 31.4 s, 4868 s of play, 155x real time
  goal     Defend the castle courtyard: survive 5 waves of skeletons
  player   speed 7.5 m/s
  wins     novice 0/8 (best 0 %), good 0/8 (best 0 %), expert 0/8 (best 0 %)
  error    unbeatable: no bot won in 24 runs; best progress 0 % (expert twinstick, seed 8) at (0.0, 0.0, 0.0)
           why: 24 of 24 runs ran out the 180 s limit without winning or losing
  warning  stuck: players get stuck at (-14.0, 0.8, 16.4): 3 of 24 runs pushed for 161.8 s on average without moving 1 m
           why: nearest solid: a 6.0 x 4.1 x 1.7 m block at (-13.0, 2.0, 16.0)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  boring: 180 s without a score, pickup, hit or checkpoint (expert twinstick, seed 7, from 0 s near (-14.9, 0.9, 11.6)); median longest quiet stretch 160 s
           fix: put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch
  warning  camera_sky: the camera shows only sky in 4 of 28 runs: 1.3 s from 26.0 s (good explorer, seed 503), player at (167.8, 0.2, -42.1), camera at (163.2, 12.2, -50.8)
           fix: aim the camera at the ground the player stands on: a higher follow looking down (g.camera.follow(player, { distance, height })), or put scenery or a floor in view
  info     loss_cluster: 2 of 3 losses "Out of lives" within 3 m of (55.3, -13.2, -124.9), after 114 s on average
  sweep    tune enemy_speed (novice/expert wins): 1 -> 0/0 %, 2.25 -> 0/0 %, 3 -> 0/0 %, 3.5 -> 0/0 %, 4.75 -> 0/0 %, 6 -> 0/0 %
  sweep    tune waves (novice/expert wins): 2 -> 0/0 %, 3.5 -> 0/0 %, 5 -> 0/0 %, 6.5 -> 0/0 %, 8 -> 0/0 %
  sweep    tune fire_cooldown (novice/expert wins): 0.08 -> 0/0 %, 0.16 -> 0/0 %, 0.24 -> 0/0 %, 0.32 -> 0/0 %, 0.4 -> 0/0 %
```

</details>

`playset.screenshot` {"path": "games/skeleton-siege.js", "at": 12, "angles": "game,top"}

<details><summary>result</summary>

```text
saved games/.playset/skeleton-siege-shot.png
skeleton-siege.js at 12.0 s, 1298x372, bot twinstick, view game+top: mean brightness 0.45, dark 0 %, blown 1 %; game playing score 20; game camera: robot 106 px tall (1/7 of the view), skeletons 128 px (1/6, 1 in view)
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/ec7377ec-fa18-48a6-bb78-5e4940825a77/tool-results/mcp-playset-blob-1798047531833-433w59.png]
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "const gates = [[0, 21], [0, -21], [21, 0], [-21, 0]]", "new_text": "const gates = [[0, 13.5], [0, -13.5], [13.5, 0], [-13.5, 0]]"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 54). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "      const at = [gx + g.rand(-2, 2), 0, gz + g.rand(-1, 1)]", "new_text": "      const j = g.rand(-2, 2)\n      const at = gx === 0 ? [j, 0, gz] : [gx, 0, j]"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 68). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "// gate posts", "new_text": "// iron portcullis gates (closed; skeletons rise from the gateways)\nfor (const s of [-1, 1]) {\n  g.spawn(\"block\", { at: [0, 0, s * W], size: [8, 3.6, 0.4], color: \"#3a3a40\" })\n  g.spawn(\"block\", { at: [s * W, 0, 0], size: [0.4, 3.6, 8], color: \"#3a3a40\" })\n}\n// gate torches"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 25). Next: check.
```

</details>

`playset.playtest` {"path": "games/skeleton-siege.js", "runs": 8, "seconds": 180}

<details><summary>result</summary>

```text
skeleton-siege.js: NOT beatable: unbeatable: no bot won in 24 runs; best progress 0 % (expert twinstick, seed 8) at (0.0, 0.0, 0.0) (1 error, 4 warnings)
  ran      28 runs (twinstick bot) in 40.2 s, 4944 s of play, 123x real time
  goal     Defend the castle courtyard: survive 5 waves of skeletons
  player   speed 7.5 m/s
  wins     novice 0/8 (best 0 %), good 0/8 (best 0 %), expert 0/8 (best 0 %)
  error    unbeatable: no bot won in 24 runs; best progress 0 % (expert twinstick, seed 8) at (0.0, 0.0, 0.0)
           why: 24 of 24 runs ran out the 180 s limit without winning or losing
  warning  stuck: players get stuck at (14.6, 0.9, -14.2): 14 of 24 runs pushed for 163.4 s on average without moving 1 m
           why: nearest solid: a 1.7 x 4.1 x 6.0 m block at (16.0, 2.0, -13.0)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  stuck: players get stuck at (-14.5, 0.9, -14.3): 5 of 24 runs pushed for 159.4 s on average without moving 1 m
           why: nearest solid: a 1.7 x 4.1 x 6.0 m block at (-16.0, 2.0, -13.0)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  stuck: players get stuck at (-14.5, 0.9, 14.3): 5 of 24 runs pushed for 158.5 s on average without moving 1 m
           why: nearest solid: a 1.7 x 4.1 x 6.0 m block at (-16.0, 2.0, 13.0)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  boring: 176 s without a score, pickup, hit or checkpoint (novice twinstick, seed 2, from 4 s near (-14.8, 0.9, -14.0)); median longest quiet stretch 168 s
           fix: put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch
  sweep    tune enemy_speed (novice/expert wins): 1 -> 0/0 %, 2.25 -> 0/0 %, 3 -> 0/0 %, 3.5 -> 0/0 %, 4.75 -> 0/0 %, 6 -> 0/0 %
  sweep    tune waves (novice/expert wins): 2 -> 0/0 %, 3.5 -> 0/0 %, 5 -> 0/0 %, 6.5 -> 0/0 %, 8 -> 0/0 %
  sweep    tune fire_cooldown (novice/expert wins): 0.08 -> 0/0 %, 0.16 -> 0/0 %, 0.24 -> 0/0 %, 0.32 -> 0/0 %, 0.4 -> 0/0 %
```

</details>

`playset.api_search` {"query": "bot"}

<details><summary>result</summary>

```text
g.bot(x)
block (primitive): box, bottom at y=0; params size [x,y,z], color, bevel, roughness, metallic, emissive. g.spawn("block", { at: [0, 0, 0], size: 1.0 })  // as built 1.0 x 1.0 x 1.0 m (w h d)
cylinder (primitive): cylinder, bottom at y=0; params size, color, segments. g.spawn("cylinder", { at: [0, 0, 0], size: 1.0 })  // as built 1.0 x 1.0 x 1.0 m (w h d)
cone (primitive): cone, bottom at y=0; params size, color, segments. g.spawn("cone", { at: [0, 0, 0], size: 1.0 })  // as built 1.0 x 1.0 x 1.0 m (w h d)
capsule (primitive): smooth capsule, bottom at y=0; params size [diameter,height,diameter], color. g.spawn("capsule", { at: [0, 0, 0], size: 1.8 })  // as built 0.8 x 1.8 x 0.8 m (w h d)
prism (primitive): n-sided prism, bottom at y=0; params size, sides, color. g.spawn("prism", { at: [0, 0, 0], size: 1.0 })  // as built 1.0 x 1.0 x 0.9 m (w h d)
robot (character): friendly robot (Biped); params color. g.spawn("robot", { at: [0, 0, 0], size: 1.6 })  // as built 0.8 x 1.6 x 0.5 m (w h d), at is the base
AGENTS.md:24: playset playtest game.js     # bots play it and report
AGENTS.md:74: g.goal("Reach the top without touching lava")   // what winning means, shown and given to bots
AGENTS.md:106: - characters `hero`, `knight`, `robot`, `wizard`, `skeleton`, `slime`, `bat`, `ghost`, `golem`
AGENTS.md:188: place and time. Returns `{ player, rivals }`. Playtest bots drive the player's kart by themselves.
AGENTS.md:190: Race rivals rubber band (`rubberBand`): when the track has boost pads, a rival ahead of the player eases off 0.6% of its pace per metre of lead, at most 12% (reached 20 m ahead); on a track without pads rivals ahead keep their pace. In both cases a rival more than 6% of a lap behind gains at most 4%. It scales the `skill` you set, so faster skills stay faster. `g.race({ rubberBand: true })` eases rivals with or without pads; `false` removes both the easing and the catch-up, so rivals drive at `skill` whatever the player does.
AGENTS.md:206: g.spawn("robot", { control: "twinstick", tag: "player" })     // move + aim with mouse, fire
AGENTS.md:377: g.ui.bar(fuel / 100, { at: "bottom", color: "orange" })
AGENTS.md:383: `center`, `right`, `bottom-left`, `bottom`, `bottom-right`; `x`, `y` offsets and `size` in pixels
```

</details>

`playset.clip` {"path": "games/skeleton-siege.js", "seconds": 30, "angle": "top", "fps": 4}

<details><summary>result</summary>

```text
files: games/.playset/skeleton-siege-clip.gif, games/.playset/skeleton-siege-clip-sheet.png
games/.playset/skeleton-siege-clip.gif 30.0 s from 0.0 s, 640x360 at 4 fps, 1046 KB; bot twinstick; on average 1 % of pixels change per frame, 9 of 119 frames identical to the previous one; game playing score 30
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/ec7377ec-fa18-48a6-bb78-5e4940825a77/tool-results/mcp-playset-blob-1798047592081-b4ags9.png]
```

</details>

`playset.screenshot` {"path": "games/skeleton-siege.js", "at": 25, "angles": "game,overview"}

<details><summary>result</summary>

```text
saved games/.playset/skeleton-siege-shot.png
skeleton-siege.js at 25.0 s, 1298x372, bot twinstick, view game+overview: mean brightness 0.32, dark 0 %, blown 1 %; game playing score 30; game camera: robot 108 px tall (1/7 of the view), skeletons 126 px (1/6, 1 in view)
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/ec7377ec-fa18-48a6-bb78-5e4940825a77/tool-results/mcp-playset-blob-1798047595954-piou7z.png]
```

</details>

`playset.run_steps` {"path": "games/skeleton-siege.js", "inputs": ".900", "screenshot": true}

<details><summary>result</summary>

```text
900 frames (15.00 s) of skeleton-siege.js
state playing score 0 health 5 lives 3

player every 0.5 s:
  0.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  1.00 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  1.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  2.00 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  2.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  3.00 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  3.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  4.00 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  4.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  5.00 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  5.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  6.00 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  6.43 s  player (0.07, 0.65, -1.96)  speed 2.9 m/s  vy 0.7
  6.93 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy -0.0  grounded
  7.43 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
  7.93 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
  8.43 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
  8.93 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
  9.43 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
  9.93 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
 10.43 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
 10.93 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
 11.43 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
 11.93 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
 12.43 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
 12.93 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
 13.43 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
 13.93 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
 14.43 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
 14.93 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded

events:
  0.02 s  touch ground#0 robot#25 ground|player
  0.02 s  touch robot#25 block#26 player|
  6.22 s  touch robot#25 skeleton#161 player|enemy
  6.22 s  hit robot#25 skeleton#161 1
  6.58 s  touch robot#25 skeleton#161 player|enemy
  6.73 s  touch robot#25 block#26 player|

[image: the agent looked 
... (176 more characters)
```

</details>

**Claude:** Skeletons only hurt the robot once, then stand next to it without attacking. I'm adding a proper melee attack and a scripted bot that aims at the nearest skeleton.

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "  g.metric(\"enemies\", g.count(\"enemy\"))\n})", "new_text": "  g.metric(\"enemies\", g.count(\"enemy\"))\n  // skeleton sword attacks\n  for (const s of g.all(\"enemy\")) {\n    s.data.cd = (s.data.cd ?? 0.6) - dt\n    if (s.data.cd <= 0 && s.dist(player) < 1.6) {\n      s.data.cd = attackEvery\n      s.lookAt(player)\n      g.sfx(\"swing\", { vol
... (518 more characters)

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 55). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "const fireRate = ", "new_text": "const attackEvery = g.tune(\"attack_every\", 1.2, { min: 0.6, max: 2.5 })\nconst fireRate = "}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 8). Next: check.
```

</details>

`playset.check` {"path": "games/skeleton-siege.js", "seconds": 20}

<details><summary>result</summary>

```text
skeleton-siege.js: ok (0 warnings); next: playtest for win rates and difficulty
  ran      3 runs (twinstick bot) in 0.9 s, 58 s of play
  goal     Defend the castle courtyard: survive 5 waves of skeletons
  player   speed 7.5 m/s

[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/ec7377ec-fa18-48a6-bb78-5e4940825a77/tool-results/mcp-playset-blob-1798047615504-omcjo5.png]
```

</details>

`playset.playtest` {"path": "games/skeleton-siege.js", "runs": 8, "seconds": 180}

<details><summary>result</summary>

```text
skeleton-siege.js: NOT beatable: script_error: TypeError: cannot read property 'pos' of null at line 73:32 in 2 of 32 runs, first after 24.6 s (good scrip... (2 errors, 4 warnings)
  ran      32 runs (twinstick bot) in 44.5 s, 5238 s of play, 118x real time
  goal     Defend the castle courtyard: survive 5 waves of skeletons
  player   speed 7.5 m/s
  wins     novice 0/8 (best 0 %), good 0/8 (best 0 %), expert 0/8 (best 0 %)
  error    script_error: TypeError: cannot read property 'pos' of null at line 73:32 in 2 of 32 runs, first after 24.6 s (good script, seed 701)
           why: line 73: const e = g.nearest("enemy", p.pos)
           fix: a value is null or undefined here. g.find(tag) returns null when nothing has that tag (yet), and destroyed entities stop working; check before use.
  error    unbeatable: no bot won in 24 runs; best progress 0 % (expert twinstick, seed 8) at (0.0, 0.0, 0.0)
           why: 24 of 24 runs ran out the 180 s limit without winning or losing
  warning  stuck: players get stuck at (14.6, 0.9, -14.2): 14 of 28 runs pushed for 163.4 s on average without moving 1 m
           why: nearest solid: a 1.7 x 4.1 x 6.0 m block at (16.0, 2.0, -13.0)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  stuck: players get stuck at (-14.5, 0.9, -14.3): 5 of 28 runs pushed for 159.4 s on average without moving 1 m
           why: nearest solid: a 1.7 x 4.1 x 6.0 m block at (-16.0, 2.0, -13.0)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  stuck: players get stuck at (-14.5, 0.9, 14.3): 5 of 28 runs pushed for 158.5 s on average without moving 1 m
           why: nearest solid: a 1.7 x 4.1 x 6.0 m block at (-16.0, 2.0, 13.0)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  boring: 176 s without a score, pickup, hit or checkpoint (novice twinstick, seed 2, from 4 s near (-14.8, 0.9, -14.0)); median longest quiet stretch 168 s
           fix: put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch
  sweep    tune enemy_speed (novice/expert wins): 1 -> 0/0 %, 2.25 -> 0/0 %, 3 -> 0/0 %, 3.5 -> 0/0 %, 4.75 -> 0/0 %, 6 -> 0/0 %
  sweep    tune waves (novice/expert wins): 2 -> 0/0 %, 3.5 -> 0/0 %, 5 -> 0/0 %, 6.5 -> 0/0 %, 8 -> 0/0 %
  sweep    tune attack_every (novice/expert wins): 0.6 -> 0/0 %, 1.07 -> 0/0 %
... (58 more characters)
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "  g.spawn(\"castle_tower\", { at: [x, 0, z], params: { roof_color: \"darkred\" } })", "new_text": "  g.spawn(\"castle_tower\", { at: [x, 0, z], params: { roof_color: \"darkred\" } })\n  // solid buttress so nobody wedges into the tower corner\n  g.spawn(\"block\", { at: [Math.sign(x) * 14, 0, Math.sign(z) * 14], size: [4, 2.5, 4], color: \"stone\", 
... (12 more characters)

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 24). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "  const p = g.player\n  const e", "new_text": "  const p = g.player\n  if (!p || !p.alive) return { move: [0, 0] }\n  const e"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 73). Next: check.
```

</details>

`playset.playtest` {"path": "games/skeleton-siege.js", "runs": 6, "seconds": 180, "bot": "script", "fixes": false}

<details><summary>result</summary>

```text
skeleton-siege.js: NOT beatable: unbeatable: no bot won in 18 runs; best progress 0 % (expert script, seed 6) at (0.0, 0.0, 0.0) (1 error, 3 warnings)
  ran      22 runs (script bot) in 3.2 s, 3675 s of play, 1,161x real time
  goal     Defend the castle courtyard: survive 5 waves of skeletons
  player   speed 7.5 m/s
  wins     novice 0/6 (best 0 %), good 0/6 (best 0 %), expert 0/6 (best 0 %)
  error    unbeatable: no bot won in 18 runs; best progress 0 % (expert script, seed 6) at (0.0, 0.0, 0.0)
           why: 18 of 18 runs ran out the 180 s limit without winning or losing
  warning  stuck: players get stuck at (-15.4, 0.9, 3.7): 8 of 18 runs pushed for 150.7 s on average without moving 1 m
           why: nearest solid: a 0.4 x 1.8 x 0.4 m block at (-16.0, 0.9, 4.5)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  stuck: players get stuck at (-15.4, 0.9, -3.7): 2 of 18 runs pushed for 149.0 s on average without moving 1 m
           why: nearest solid: a 0.4 x 1.8 x 0.4 m block at (-16.0, 0.9, -4.5)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  boring: 173 s without a score, pickup, hit or checkpoint (novice script, seed 2, from 7 s near (5.8, 0.9, -11.0)); median longest quiet stretch 166 s
           fix: put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch
```

</details>

`playset.run_steps` {"path": "games/skeleton-siege.js", "inputs": "F1200", "screenshot": true}

<details><summary>result</summary>

```text
1200 frames (20.00 s) of skeleton-siege.js
state playing score 30 health 6 lives 2

player every 0.5 s:
  0.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  1.00 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  1.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  2.00 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  2.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  3.00 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  3.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  4.00 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  4.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  5.00 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  5.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  5.97 s  player (0.01, 0.13, -2.89)  speed 6.7 m/s  vy 4.7  grounded
  6.43 s  player (0.08, 0.11, -1.87)  speed 0.0 m/s  vy -4.7  grounded
  6.93 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
  7.43 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
  7.93 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
  8.37 s  player (0.09, 0.13, -1.76)  speed 6.7 m/s  vy 4.7  grounded
  8.87 s  player (0.16, 0.03, -0.75)  speed 0.0 m/s  vy -0.0  grounded
  9.37 s  player (0.16, 0.05, -0.75)  speed 0.0 m/s  vy 0.0  grounded
  9.87 s  player (0.16, 0.05, -0.75)  speed 0.0 m/s  vy 0.0  grounded
 10.37 s  player (0.16, 0.05, -0.75)  speed 0.0 m/s  vy 0.0  grounded
 10.80 s  player (0.18, 0.27, -0.43)  speed 6.1 m/s  vy 4.0
 11.28 s  player (0.23, 0.04, 0.38)  speed 0.0 m/s  vy -0.0  grounded
 11.73 s  player (0.23, 0.05, 0.38)  speed 0.0 m/s  vy 0.0  grounded
 12.23 s  player (0.23, 0.05, 0.38)  speed 0.0 m/s  vy 0.0  grounded
 12.70 s  player (0.23, 0.05, 0.38)  speed 0.0 m/s  vy 0.0  grounded
 13.17 s  player (0.24, 0.13, 0.49)  speed 6.7 m/s  vy 4.7  grounded
 13.60 s  player (0.31, 0.26, 1.50)  speed 0.0 m/s  vy -4.0
 14.10 s  player (0.31, 0.05, 1.50)  speed 0.0 m/s  vy 0.0  grounded
 14.60 s  player (0.31, 0.05, 1.50)  speed 0.0 m/s  vy 0.0  grounded
 15.10 s  player (0.31, 0.05, 1.50)  speed 0.0 m/s  vy 0.0  grounded
 15.57 s  player (0.32, 0.13, 1.62)  speed 6.7 m/s  vy 4.7  grounded
 16.03 s  player (0.39, 0.11, 2.63)  speed 0.0 m/s  vy -4.7  grounded
 16.53 s  player (0.39, 0.05, 2.63)  speed 0.0 m/s  vy 0.0  grounded
 17.03 s  player (0.39, 0.05, 2.63)  speed 
... (2113 more characters)
```

</details>

`playset.screenshot` {"path": "games/skeleton-siege.js", "at": 30, "angles": "top", "bot": "none"}

<details><summary>result</summary>

```text
saved games/.playset/skeleton-siege-shot.png
skeleton-siege.js at 30.0 s, 1280x720, bot none, view top: mean brightness 0.42, dark 0 %, blown 0 %; game playing score 0; game camera: robot 97 px tall (1/7 of the view), skeletons 93 px (1/8, 5 in view)
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/ec7377ec-fa18-48a6-bb78-5e4940825a77/tool-results/mcp-playset-blob-1798047685593-rj219m.png]
```

</details>

`playset.read_file` {"path": "games/skeleton-siege.js", "offset": 28, "limit": 60}

<details><summary>result</summary>

```text
28	}
   29	// iron portcullis gates (closed; skeletons rise from the gateways)
   30	for (const s of [-1, 1]) {
   31	  g.spawn("block", { at: [0, 0, s * W], size: [8, 3.6, 0.4], color: "#3a3a40" })
   32	  g.spawn("block", { at: [s * W, 0, 0], size: [0.4, 3.6, 8], color: "#3a3a40" })
   33	}
   34	// gate torches
   35	for (const [x, z] of [[-4.5, W], [4.5, W], [-4.5, -W], [4.5, -W], [W, -4.5], [W, 4.5], [-W, -4.5], [-W, 4.5]]) {
   36	  g.spawn("torch", { at: [x, 0, z], light: { color: "orange", intensity: 2, range: 8 } })
   37	}
   38	
   39	// --- Courtyard props for cover ---
   40	g.spawn("well", { at: [0, 0, 4] })
   41	for (const [x, z] of [[-8, 6], [8, -7], [-7, -8], [9, 8]]) g.spawn("crate", { at: [x, 0, z] })
   42	for (const [x, z] of [[-10, 10], [10, -10], [11, 11], [-11, -11]]) g.spawn("barrel", { at: [x, 0, z] })
   43	g.spawn("market_stall", { at: [-10, 0, 0], rot: 90 })
   44	g.spawn("market_stall", { at: [10, 0, 1], rot: -90 })
   45	
   46	// Outside scenery
   47	g.scatter(["pine", "tree", "rock", "bush"], { count: 90, radius: 60, inner: 24, seed: 3 })
   48	
   49	// --- Shooting ---
   50	let cooldown = 0
   51	g.onUpdate((dt) => {
   52	  cooldown -= dt
   53	  if (g.input.fire && cooldown <= 0) {
   54	    player.shoot(undefined, { speed: 24, damage: 1 })
   55	    g.sfx("shoot", { volume: 0.4 })
   56	    cooldown = fireRate
   57	  }
   58	  g.ui.text("Wave " + wave + " / " + waves + "   Skeletons " + g.count("enemy"), { at: "top", size: 26, y: 50 })
   59	  g.metric("enemies", g.count("enemy"))
   60	  // skeleton sword attacks
   61	  for (const s of g.all("enemy")) {
   62	    s.data.cd = (s.data.cd ?? 0.6) - dt
   63	    if (s.data.cd <= 0 && s.dist(player) < 1.6) {
   64	      s.data.cd = attackEvery
   65	      s.lookAt(player)
   66	      g.sfx("swing", { volume: 0.5 })
   67	      player.damage(1, s)
   68	    }
   69	  }
   70	})
   71	
   72	// Bot: shoot the nearest skeleton, back away when one gets close
   73	g.bot(() => {
   74	  const p = g.player
   75	  if (!p || !p.alive) return { move: [0, 0] }
   76	  const e = g.nearest("enemy", p.pos)
   77	  if (!e) return { move: [-p.x / 10, -p.z / 10] }
   78	  const d = e.dist(p)
   79	  const away = g.norm([p.x - e.x, 0, p.z - e.z])
   80	  const center = [-p.x * 0.08, -p.z * 0.08]
   81	  const mv = d < 5 ? [away[0] + center[0], away[2] + center[1]] : [center[0], center[1]]
   82	  return { move: mv, aim: [...e.pos], fire: true }
   83	})
   84	
   85	// --- Waves of s
... (161 more characters)
```

</details>

**Claude:** Still debugging why bots can't clear waves: some skeletons get stuck behind props. I'm adding a stuck-skeleton fix and clearing the gate pockets.

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "// Bot: shoot the nearest skeleton, back away when one gets close\ng.bot(() => {\n  const p = g.player\n  if (!p || !p.alive) return { move: [0, 0] }\n  const e = g.nearest(\"enemy\", p.pos)\n  if (!e) return { move: [-p.x / 10, -p.z / 10] }\n  const d = e.dist(p)\n  const away = g.norm([p.x - e.x, 0, p.z - e.z])\n  const center = [-p.x * 0.08, -p.z
... (623 more characters)

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 71). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "light: { color: \"orange\", intensity: 2, range: 8 } })", "new_text": "body: \"none\", light: { color: \"orange\", intensity: 2, range: 8 } })"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 36). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "for (const [x, z] of [[-4.5, W], [4.5, W], [-4.5, -W], [4.5, -W], [W, -4.5], [W, 4.5], [-W, -4.5], [-W, 4.5]]) {", "new_text": "for (const [x, z] of [[-4.5, W - 1.2], [4.5, W - 1.2], [-4.5, 1.2 - W], [4.5, 1.2 - W], [W - 1.2, -4.5], [W - 1.2, 4.5], [1.2 - W, -4.5], [1.2 - W, 4.5]]) {"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 34). Next: check.
```

</details>

`playset.playtest` {"path": "games/skeleton-siege.js", "runs": 8, "seconds": 180}

<details><summary>result</summary>

```text
skeleton-siege.js: beatable: novice 7/8, good 6/8, expert 7/8; fastest win 81.1 s (0 errors, 4 warnings)
  ran      28 runs (twinstick bot) in 3.4 s, 3800 s of play, 1,123x real time
  goal     Defend the castle courtyard: survive 5 waves of skeletons
  player   speed 7.5 m/s
  wins     novice 7/8 (131 s), good 6/8 (161 s), expert 7/8 (151 s)
  warning  stuck: players get stuck at (14.8, 0.9, -11.5): 20 of 24 runs pushed for 27.2 s on average without moving 1 m
           why: nearest solid: a 1.7 x 4.1 x 6.0 m block at (16.0, 2.0, -13.0)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  stuck: players get stuck at (14.6, 0.9, 11.4): 8 of 24 runs pushed for 40.8 s on average without moving 1 m
           why: nearest solid: a 1.7 x 4.1 x 6.0 m block at (16.0, 2.0, 13.0)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  stuck: players get stuck at (11.6, 0.9, -14.8): 9 of 24 runs pushed for 29.6 s on average without moving 1 m
           why: nearest solid: a 6.0 x 4.1 x 1.7 m block at (13.0, 2.0, -16.0)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  boring: 56 s without a score, pickup, hit or checkpoint (novice twinstick, seed 1, from 99 s near (14.9, 0.9, -11.5)); median longest quiet stretch 25 s
           fix: put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch
```

</details>

**Claude:** Bots can win now (novice 7/8, good 6/8, expert 7/8). Next I'm smoothing the corners where they still get wedged.

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "  g.spawn(\"block\", { at: [Math.sign(x) * 14, 0, Math.sign(z) * 14], size: [4, 2.5, 4], color: \"stone\", rot: 45 })", "new_text": "  g.spawn(\"cylinder\", { at: [x, 0, z], size: [10, 2.2, 10], color: \"stone\" })"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 26). Next: check.
```

</details>

`playset.playtest` {"path": "games/skeleton-siege.js", "runs": 8, "seconds": 180}

<details><summary>result</summary>

```text
skeleton-siege.js: beatable: novice 7/8, good 8/8, expert 8/8; fastest win 62.9 s (0 errors, 4 warnings)
  ran      28 runs (twinstick bot) in 2.6 s, 3121 s of play, 1,214x real time
  goal     Defend the castle courtyard: survive 5 waves of skeletons
  player   speed 7.5 m/s
  wins     novice 7/8 (115 s), good 8/8 (101 s), expert 8/8 (139 s)
  warning  stuck: players get stuck at (11.0, 0.9, 14.1): 11 of 24 runs pushed for 36.8 s on average without moving 1 m
           why: nearest solid: a 6.0 x 4.1 x 1.7 m block at (13.0, 2.0, 16.0)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  stuck: players get stuck at (-14.1, 0.9, -11.0): 8 of 24 runs pushed for 37.5 s on average without moving 1 m
           why: nearest solid: a 1.7 x 4.1 x 6.0 m block at (-16.0, 2.0, -13.0)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  stuck: players get stuck at (14.0, 0.9, 11.1): 8 of 24 runs pushed for 35.1 s on average without moving 1 m
           why: nearest solid: a 1.7 x 4.1 x 6.0 m block at (16.0, 2.0, 13.0)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  boring: 40 s without a score, pickup, hit or checkpoint (expert twinstick, seed 1, from 25 s near (10.0, 0.9, -3.2)); median longest quiet stretch 16 s
           fix: put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "  g.metric(\"enemies\", g.count(\"enemy\"))", "new_text": "  g.metric(\"enemies\", g.count(\"enemy\"))\n  // the walls are slippery with moss: sliding along them nudges you back into the yard\n  if (player.alive && (Math.abs(player.x) > 13 || Math.abs(player.z) > 13)) {\n    player.push([-Math.sign(player.x) * (Math.abs(player.x) > 13 ? 18 : 0) * dt
... (76 more characters)

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 58). Next: check.
```

</details>

`playset.playtest` {"path": "games/skeleton-siege.js", "runs": 8, "seconds": 180}

<details><summary>result</summary>

```text
skeleton-siege.js: beatable: novice 7/8, good 8/8, expert 8/8; fastest win 81.0 s (0 errors, 4 warnings)
  ran      28 runs (twinstick bot) in 2.3 s, 3012 s of play, 1,332x real time
  goal     Defend the castle courtyard: survive 5 waves of skeletons
  player   speed 7.5 m/s
  wins     novice 7/8 (122 s), good 8/8 (110 s), expert 8/8 (117 s)
  warning  stuck: players get stuck at (11.0, 0.9, 14.0): 12 of 24 runs pushed for 36.4 s on average without moving 1 m
           why: nearest solid: a 0.9 x 1.0 x 0.9 m block at (11.0, 0.5, 11.0)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  stuck: players get stuck at (-11.0, 0.9, -14.1): 9 of 24 runs pushed for 27.1 s on average without moving 1 m
           why: nearest solid: a 6.0 x 4.1 x 1.7 m block at (-13.0, 2.0, -16.0)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  stuck: players get stuck at (14.7, 0.9, -10.8): 13 of 24 runs pushed for 6.8 s on average without moving 1 m
           why: nearest solid: a 1.7 x 4.1 x 6.0 m block at (16.0, 2.0, -13.0)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  boring: 45 s without a score, pickup, hit or checkpoint (novice twinstick, seed 7, from 38 s near (-10.9, 0.9, 14.8)); median longest quiet stretch 16 s
           fix: put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch
  info     loss_cluster: 2 of 4 losses "Out of lives" within 3 m of (4.5, 0.9, -15.1), after 59 s on average
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "  g.spawn(\"cylinder\", { at: [x, 0, z], size: [10, 2.2, 10], color: \"stone\" })", "new_text": "  g.spawn(\"block\", { at: [x, 0, z], size: [18, 2.2, 11.3], rot: Math.sign(x) === Math.sign(z) ? 45 : -45, color: \"stone\" })"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 26). Next: check.
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "for (const [x, z] of [[-10, 10], [10, -10], [11, 11], [-11, -11]]) g.spawn(\"barrel\", { at: [x, 0, z] })\ng.spawn(\"market_stall\", { at: [-10, 0, 0], rot: 90 })\ng.spawn(\"market_stall\", { at: [10, 0, 1], rot: -90 })", "new_text": "for (const [x, z] of [[-4, 9], [5, -9], [9, 4], [-9, -4]]) g.spawn(\"barrel\", { at: [x, 0, z] })\ng.spawn(\"market_
... (96 more characters)

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 41). Next: check.
```

</details>

`playset.playtest` {"path": "games/skeleton-siege.js", "runs": 8, "seconds": 180}

<details><summary>result</summary>

```text
skeleton-siege.js: beatable: novice 0/8, good 0/8, expert 1/8; fastest win 54.0 s (0 errors, 2 warnings)
  ran      28 runs (twinstick bot) in 45.9 s, 4440 s of play, 97x real time
  goal     Defend the castle courtyard: survive 5 waves of skeletons
  player   speed 7.5 m/s
  wins     novice 0/8 (best 0 %), good 0/8 (best 0 %), expert 1/8 (54 s)
  warning  too_hard: even the expert bot wins only 1/8; novice 0/8
           fix: make the hardest part easier (see the loss and stuck findings), or sweep a g.tune value; or g.tune("enemy_speed", 1) (line 7): no value in 1..6 hits the band; 1 comes closest (novice 0 %, expert 50 %)
  warning  boring: 174 s without a score, pickup, hit or checkpoint (novice twinstick, seed 1, from 6 s near (-11.8, 0.9, 8.9)); median longest quiet stretch 163 s
           fix: put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch
  sweep    tune enemy_speed (novice/expert wins): 1 -> 0/50 %, 2.25 -> 0/0 %, 3 -> 0/0 %, 3.5 -> 0/0 %, 4.75 -> 0/0 %, 6 -> 0/0 %
  sweep    tune waves (novice/expert wins): 2 -> 0/0 %, 3.5 -> 0/0 %, 5 -> 0/0 %, 6.5 -> 0/0 %, 8 -> 0/0 %
  sweep    tune attack_every (novice/expert wins): 0.6 -> 0/0 %, 1.07 -> 0/0 %, 1.2 -> 0/0 %, 1.55 -> 0/0 %, 2.02 -> 0/0 %, 2.5 -> 0/0 %
```

</details>

`playset.screenshot` {"path": "games/skeleton-siege.js", "at": 20, "angles": "top"}

<details><summary>result</summary>

```text
saved games/.playset/skeleton-siege-shot.png
skeleton-siege.js at 20.0 s, 1280x720, bot twinstick, view top: mean brightness 0.42, dark 0 %, blown 0 %; game playing score 30; game camera: robot 102 px tall (1/7 of the view)
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/ec7377ec-fa18-48a6-bb78-5e4940825a77/tool-results/mcp-playset-blob-1798047784816-27kgsw.png]
```

</details>

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "rot: Math.sign(x) === Math.sign(z) ? 45 : -45, color: \"stone\" })", "new_text": "rot: (Math.sign(x) === Math.sign(z) ? 45 : -45) * Math.sign(x), color: \"#b89a7a\" })"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 27). Next: check.
```

</details>

`playset.playtest` {"path": "games/skeleton-siege.js", "runs": 8, "seconds": 180}

<details><summary>result</summary>

```text
skeleton-siege.js: NOT beatable: unbeatable: no bot won in 24 runs; best progress 0 % (expert twinstick, seed 8) at (0.0, 0.0, 0.0) (1 error, 2 warnings)
  ran      28 runs (twinstick bot) in 42.3 s, 4533 s of play, 107x real time
  goal     Defend the castle courtyard: survive 5 waves of skeletons
  player   speed 7.5 m/s
  wins     novice 0/8 (best 0 %), good 0/8 (best 0 %), expert 0/8 (best 0 %)
  error    unbeatable: no bot won in 24 runs; best progress 0 % (expert twinstick, seed 8) at (0.0, 0.0, 0.0)
           why: 24 of 24 runs ran out the 180 s limit without winning or losing
           fix: g.tune("enemy_speed", 1) (line 7): no value in 1..6 hits the band; 1 comes closest (novice 0 %, expert 50 %)
  warning  stuck: players get stuck at (-6.3, 0.9, -14.8): 2 of 24 runs pushed for 4.7 s on average without moving 1 m
           why: nearest solid: a 6.0 x 4.1 x 1.7 m block at (-7.0, 2.0, -16.0)
           fix: widen the passage, smooth the corner, or lower the step there (steps above 0.4 m need a jump)
  warning  boring: 174 s without a score, pickup, hit or checkpoint (novice twinstick, seed 1, from 6 s near (13.3, 0.9, 3.6)); median longest quiet stretch 155 s
           fix: put a pickup, an enemy or a checkpoint every 10-15 s of travel along that stretch
  sweep    tune enemy_speed (novice/expert wins): 1 -> 0/50 %, 2.25 -> 0/0 %, 3 -> 0/0 %, 3.5 -> 0/0 %, 4.75 -> 0/0 %, 6 -> 0/0 %
  sweep    tune waves (novice/expert wins): 2 -> 0/0 %, 3.5 -> 0/0 %, 5 -> 0/0 %, 6.5 -> 0/0 %, 8 -> 0/0 %
  sweep    tune attack_every (novice/expert wins): 0.6 -> 0/0 %, 1.07 -> 0/0 %, 1.2 -> 0/0 %, 1.55 -> 0/0 %, 2.02 -> 0/0 %, 2.5 -> 0/0 %
```

</details>

`playset.clip` {"path": "games/skeleton-siege.js", "seconds": 24, "angle": "top", "fps": 4}

<details><summary>result</summary>

```text
files: games/.playset/skeleton-siege-clip.gif, games/.playset/skeleton-siege-clip-sheet.png
games/.playset/skeleton-siege-clip.gif 24.0 s from 0.0 s, 640x360 at 4 fps, 746 KB; bot twinstick; on average 1 % of pixels change per frame, 22 of 95 frames identical to the previous one; game playing score 30
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/ec7377ec-fa18-48a6-bb78-5e4940825a77/tool-results/mcp-playset-blob-1798047840659-69y5lu.png]
```

</details>

**Claude:** I added corner chamfers and the bots stopped winning again, because a few skeletons go missing every wave. I'm logging skeleton positions to find where they get stuck.

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "// Skeletons that snag", "new_text": "g.every(5, () => g.log(\"SK\", g.all(\"enemy\").map((s) => s.x.toFixed(1) + \",\" + s.y.toFixed(1) + \",\" + s.z.toFixed(1)).join(\" | \")))\n// Skeletons that snag"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 75). Next: check.
```

</details>

`playset.run_steps` {"path": "games/skeleton-siege.js", "inputs": "F1800"}

<details><summary>result</summary>

```text
1800 frames (30.00 s) of skeleton-siege.js
state playing score 0 health 5 lives 1

player every 0.5 s:
  0.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  1.00 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  1.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  2.00 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  2.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  3.00 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  3.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  4.00 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  4.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  5.00 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  5.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  5.97 s  player (0.01, 0.13, -2.89)  speed 6.7 m/s  vy 4.7  grounded
  6.43 s  player (0.08, 0.11, -1.87)  speed 0.0 m/s  vy -4.7  grounded
  6.93 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
  7.43 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
  7.93 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
  8.37 s  player (1.07, 0.64, -1.97)  speed 3.2 m/s  vy 1.0
  8.87 s  player (1.20, 0.05, -1.98)  speed 0.0 m/s  vy 0.0  grounded
  9.37 s  player (1.20, 0.05, -1.98)  speed 0.0 m/s  vy 0.0  grounded
  9.80 s  player (2.22, 0.66, -1.49)  speed 2.3 m/s  vy -0.0
 10.30 s  player (2.22, 0.05, -1.49)  speed 0.0 m/s  vy 0.0  grounded
 10.80 s  player (2.22, 0.05, -1.49)  speed 0.0 m/s  vy 0.0  grounded
 11.30 s  player (2.22, 0.05, -1.49)  speed 0.0 m/s  vy 0.0  grounded
 11.73 s  player (2.44, 0.20, -1.49)  speed 6.4 m/s  vy 4.3  grounded
 12.23 s  player (3.35, 0.04, -1.47)  speed 0.0 m/s  vy 0.0  grounded
 12.73 s  player (3.35, 0.05, -1.47)  speed 0.0 m/s  vy 0.0  grounded
 13.17 s  player (4.34, 0.64, -1.36)  speed 3.2 m/s  vy 1.0
 13.67 s  player (4.47, 0.05, -1.35)  speed 0.0 m/s  vy 0.0  grounded
 14.17 s  player (4.47, 0.05, -1.35)  speed 0.0 m/s  vy 0.0  grounded
 14.60 s  player (4.47, 0.05, -1.35)  speed 0.0 m/s  vy 0.0  grounded
 15.10 s  player (4.47, 0.05, -1.35)  speed 0.0 m/s  vy 0.0  grounded
 15.60 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
 16.10 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
 16.60 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
 17.10 s  player (0.00, 0.05, -3.00)  speed 0
... (5871 more characters)
```

</details>

**Claude:** Found it: skeletons climb onto each other's heads (y = 2.6) and the shots pass under them. I'll keep them on the ground.

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "  for (const s of g.all(\"enemy\")) {\n    s.data.cd", "new_text": "  for (const s of g.all(\"enemy\")) {\n    if (s.y > 0.3) s.y = 0.05            // no climbing on each other's skulls\n    s.data.cd"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 64). Next: check.
```

</details>

`playset.run_steps` {"path": "games/skeleton-siege.js", "inputs": "F1500"}

<details><summary>result</summary>

```text
1500 frames (25.00 s) of skeleton-siege.js
state playing score 70 health 3 lives 2

player every 0.5 s:
  0.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  1.00 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  1.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  2.00 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  2.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  3.00 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  3.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  4.00 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  4.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  5.00 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  5.50 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
  5.97 s  player (0.01, 0.13, -2.89)  speed 6.7 m/s  vy 4.7  grounded
  6.43 s  player (0.08, 0.11, -1.87)  speed 0.0 m/s  vy -4.7  grounded
  6.93 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
  7.43 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
  7.93 s  player (0.08, 0.05, -1.87)  speed 0.0 m/s  vy 0.0  grounded
  8.37 s  player (1.07, 0.64, -1.97)  speed 3.2 m/s  vy 1.0
  8.87 s  player (1.20, 0.05, -1.98)  speed 0.0 m/s  vy 0.0  grounded
  9.37 s  player (1.20, 0.05, -1.98)  speed 0.0 m/s  vy 0.0  grounded
  9.73 s  player (0.88, 0.64, -2.16)  speed 0.0 m/s  vy -1.0
 10.23 s  player (0.88, 0.05, -2.16)  speed 0.0 m/s  vy 0.0  grounded
 10.73 s  player (0.88, 0.05, -2.16)  speed 0.0 m/s  vy 0.0  grounded
 11.10 s  player (1.18, 0.56, -1.99)  speed 0.0 m/s  vy -2.0
 11.60 s  player (1.18, 0.05, -1.99)  speed 0.0 m/s  vy 0.0  grounded
 12.10 s  player (1.18, 0.05, -1.99)  speed 0.0 m/s  vy 0.0  grounded
 12.53 s  player (1.40, 0.20, -1.99)  speed 6.4 m/s  vy 4.3  grounded
 12.97 s  player (1.51, 0.19, -2.04)  speed 0.0 m/s  vy -4.3
 13.47 s  player (1.51, 0.05, -2.04)  speed 0.0 m/s  vy 0.0  grounded
 13.97 s  player (1.51, 0.05, -2.04)  speed 0.0 m/s  vy 0.0  grounded
 14.40 s  player (1.51, 0.05, -2.04)  speed 0.0 m/s  vy 0.0  grounded
 14.90 s  player (1.51, 0.05, -2.04)  speed 0.0 m/s  vy 0.0  grounded
 15.40 s  player (0.00, 0.02, -3.00)  speed 0.0 m/s  vy 0.0  grounded
 15.83 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
 16.33 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s  vy 0.0  grounded
 16.83 s  player (0.00, 0.05, -3.00)  speed 0.0 m/s 
... (4456 more characters)
```

</details>

**Claude:** Waves now advance. Removing the debug log and running the playtest again.

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "g.every(5, () => g.log(\"SK\", g.all(\"enemy\").map((s) => s.x.toFixed(1) + \",\" + s.y.toFixed(1) + \",\" + s.z.toFixed(1)).join(\" | \")))\n", "new_text": ""}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 76). Next: check.
```

</details>

`playset.playtest` {"path": "games/skeleton-siege.js", "runs": 8, "seconds": 180}

<details><summary>result</summary>

```text
skeleton-siege.js: beatable: novice 8/8, good 8/8, expert 8/8; fastest win 47.9 s (0 errors, 0 warnings)
  ran      28 runs (twinstick bot) in 8.1 s, 1650 s of play, 204x real time
  goal     Defend the castle courtyard: survive 5 waves of skeletons
  player   speed 7.5 m/s
  wins     novice 8/8 (65 s), good 8/8 (60 s), expert 8/8 (54 s)
```

</details>

**Claude:** All bots now win (novice 8/8, good 8/8, expert 8/8) with no warnings. Checking the visuals before I export.

`playset.clip` {"path": "games/skeleton-siege.js", "seconds": 8, "start": 8}

<details><summary>result</summary>

```text
files: games/.playset/skeleton-siege-clip.gif, games/.playset/skeleton-siege-clip-sheet.png
games/.playset/skeleton-siege-clip.gif 8.0 s from 8.0 s, 640x360 at 15 fps, 1999 KB; kept under 3 MB: every second frame kept (7.5 fps); bot twinstick; on average 16 % of pixels change per frame, 0 of 119 frames identical to the previous one; game playing score 100
[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/ec7377ec-fa18-48a6-bb78-5e4940825a77/tool-results/mcp-playset-blob-1798047874252-tsq314.png]
```

</details>

**Claude:** The wave counter overlaps the "Wave 2" banner, so I'm moving it to the bottom of the screen, then exporting.

`playset.edit_file` {"path": "games/skeleton-siege.js", "old_text": "{ at: \"top\", size: 26, y: 50 })", "new_text": "{ at: \"bottom\", size: 26, y: -30 })"}

<details><summary>result</summary>

```text
edited games/skeleton-siege.js: replaced 1 occurrence (first at line 58). Next: check.
```

</details>

`playset.check` {"path": "games/skeleton-siege.js", "seconds": 15}

<details><summary>result</summary>

```text
skeleton-siege.js: ok (0 warnings); next: playtest for win rates and difficulty
  ran      3 runs (twinstick bot) in 0.9 s, 44 s of play
  goal     Defend the castle courtyard: survive 5 waves of skeletons
  player   speed 7.5 m/s

[image: the agent looked at a rendered frame]
[Image: source: ~/.claude/projects/-tmp-gallery-skeleton-siege/ec7377ec-fa18-48a6-bb78-5e4940825a77/tool-results/mcp-playset-blob-1798047878511-jtxh5f.png]
```

</details>

`playset.playtest` {"path": "games/skeleton-siege.js", "runs": 8, "seconds": 180, "fixes": false}

`playset.export_web` {"path": "games/skeleton-siege.js", "out": "dist/skeleton-siege.html", "title": "Skeleton Siege"}

<details><summary>result</summary>

```text
skeleton-siege.js: beatable: novice 8/8, good 8/8, expert 8/8; fastest win 47.9 s (0 errors, 0 warnings)
  ran      28 runs (twinstick bot) in 7.7 s, 1650 s of play, 213x real time
  goal     Defend the castle courtyard: survive 5 waves of skeletons
  player   speed 7.5 m/s
  wins     novice 8/8 (65 s), good 8/8 (60 s), expert 8/8 (54 s)
```

</details>

<details><summary>result</summary>

```text
wrote dist/skeleton-siege.html (3.25 MB, engine 2.30 MB packed); open it in a browser or put it on any static host
```

</details>

**Claude:** I've built **Skeleton Siege** and exported it as a single web page you can open from disk: **`dist/skeleton-siege.html`** (3.25 MB). The source is `games/skeleton-siege.js`.

**How it plays**
- You control a small robot inside a walled castle courtyard at sunset. WASD moves, the mouse aims, clicking fires and Shift dashes.
- Skeletons rise out of the four iron gates in 5 waves. Each wave is bigger than the last, and from wave 4 they take three hits instead of two.
- Skeletons attack with swords when they reach you. You have 6 health and 3 lives, and killed skeletons sometimes drop hearts.
- Surviving the final wave wins ("The castle stands!"). The bottom of the screen shows the wave and how many skeletons are left.
- The courtyard has a well, market stalls, crates and barrels for cover, with torches at the gates, corner towers and trees outside the walls.

**Testing:** the last check had no errors or warnings. In the last playtest the bots won every run at all three skill levels (8 of 8 each), taking 54–65 seconds on average. The tool didn't flag it as too easy, but since even the beginner bot always wins, you may want it harder: the `enemy_speed`, `attack_every` and `waves` settings at the top of the file are the easiest to change.

**Problems I fixed during testing**
- Waves never finished at first: skeletons spawning outside the walls got stuck on them, and others climbed onto each other's heads where shots passed underneath. They now appear just inside closed gates and stay on the ground. Any skeleton that stays stuck for 2 seconds reappears at a gate.
- Skeletons hurt you once and then just stood next to you. They now swing at you about every 1.2 seconds.
- Bots kept getting wedged in the corners, so I filled each inside corner with an angled stone block. From above you can see those blocks sticking out past the walls, which looks a bit odd.
- The wave counter overlapped the "Wave N" announcements, so I moved it to the bottom of the screen.

One leftover: there's a small bit of code meant to push the player back from the walls that didn't seem to do anything. It's harmless, but it can be deleted.

