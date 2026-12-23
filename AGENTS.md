# Making games with Playset

A Playset game is one JavaScript file, `game.js`. Top-level code runs once and builds the scene;
callbacks do the rest. Everything is on the global `g`. Units are metres and seconds, Y is up,
angles are degrees, models face +Z.

```js
g.title("Coin Dash", { goal: "Collect every coin, then reach the flag" })
g.world({ sky: "day", ground: "grass" })
const hero = g.spawn("hero", { at: [0, 0, 0], control: "platformer", tag: "player" })
for (let i = 0; i < 8; i++) g.spawn("coin", { at: [0, 1, 4 + i * 2], tag: "pickup" })
g.spawn("flag", { at: [0, 0, 22], tag: "goal" })
g.scatter(["tree", "pine", "rock", "flowers"], { count: 80 })
g.music("upbeat")
```

That is a complete game: the camera follows the player, coins are collected with a sound and
sparkles, the score shows, touching the flag wins, falling off costs a life, and there is a title
card and an end card with restart. Add callbacks only for what is different about your game.

```sh
playset run game.js          # window, hot reload on save, F12 screenshot, F5 reload
playset check game.js        # load and step headless, print errors and warnings
playset playtest game.js     # bots play it and report
playset shot game.js         # render a screenshot without a window
```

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
- Errors point at your line: `game.js:12:5: g.spawn: unknown prefab "tre". Did you mean "tree"?`.
  A runtime error freezes the game with the message on screen until you save a fix.

## World

```js
g.world({ sky: "sunset", ground: "grass", fog: 0.5 })
g.world({ ground: false })                            // sky islands: haze and a sea of clouds below, no hacks needed
g.world({ ground: "sand", backdrop: "desert", water: 0.2 })
g.world({ gravity: 12, killY: -20 })                  // lower gravity, fall limit
```

| option | meaning |
|---|---|
| `sky` | `golden` (default: low warm sun, long shadows), `day`, `sunset`, `night`, `overcast`, `desert`, `snow`, `space`, `dawn`, `cave` |
| `ground` | a colour name (`"grass"`, `"sand"`, `"snow"`), `true` (sky default) or `false`; `groundSize` (240) |
| `decor` | `true` (default): at load the play space is dressed with grass, flowers, bushes, rocks and trees around it (low cover inside, trees further out); skipped when the game calls `g.scatter` itself; `false` turns it off |
| `terrain` | `"island"` (land with beaches in the sea), `"hills"`; shaped ground with collision, tracks and scatter follow it |
| `backdrop` | distant `"mountains"` (default with ground), `"hills"`, `"desert"`, `"snow"` or `false` |
| `fog` | 0..1 amount, `fogColor` |
| `water` | water surface height, `waterColor` |
| `sun` | elevation in degrees or a direction; `sunColor`, `sunIntensity`, `ambient` |
| `gravity` | metres per second squared, default 20 |
| `killY` | falling below this costs a life (default: 12 m below the lowest solid) |
| look | `bloom`, `outline`, `toon`, `exposure`, `saturation`, `contrast`, `vignette`, `ao`, `clouds`, `stars`, `skyColor`, `horizon`, `shadowDistance` |

```js
g.title("Lava Leap")                       // title card and window title
g.goal("Reach the top without touching lava")   // what winning means, shown and given to bots
g.title("Putt Park", { goal: "Sink the ball in three holes", controls: "A/D aim, W/S power, Space putt" })
```

The title card and the controls hint show the keys of the player's controller. When your game
reads keys itself (`g.key`, `g.onKey`), say what they do with `controls`: comma-separated items,
each the keys then what they do.

## Spawning

```js
const crate = g.spawn("crate", { at: [2, 0, 5] })
const pad = g.spawn("block", { at: [0, 0, 10], size: [4, 0.5, 4] })   // no colour: a grass-topped toy platform
const lamp = g.spawn("lamp", { at: [3, 0, 3], light: { color: "orange", range: 10 } })
const gem = g.spawn("gem", { at: [0, 1, 6], tag: "pickup", value: 5, spin: 90, bob: 0.2 })
g.spawn("ramp", { at: [0, 0, 6], size: [4, 2, 6] })              // base at y 0, rises along +Z from z 3 to z 9
g.spawn("ramp", { at: [0, 0.5, 7], size: [4, 5, 8], rot: 180 })  // drops 5 m along +Z: from a platform edge at z 3 down to z 11
```

Prefabs (`g.names("prefabs")` lists all 128; `api_search` finds them by word). Reach for a themed
prefab before building one from blocks:
- primitives `block`/`box`, `rounded_block`, `sphere`, `cylinder`, `cone`, `capsule`, `torus`, `ramp`
  (rises along +Z, the way a player at `rot: 0` faces), `prism`, `plane`, `water`
- nature `tree`, `pine`, `palm`, `birch`, `dead_tree`, `bush`, `rock`, `rock_flat`, `rock_tall`,
  `boulder`, `cliff`, `grass`, `flowers`, `mushroom`, `log`, `stump`, `cloud`, `mountain`, `cactus`
- sky islands `floating_island` (`at` is the grass top; `params: { radius: 3, depth }`, flat walkable top)
- desert and canyon `mesa`, `arch_rock`, `cactus`
- props `crate`, `barrel`, `chest`, `flag`, `checkpoint`, `sign`, `fence`, `lamp`, `torch`, `bench`,
  `well`, `cannon`, `bomb`, `spring`, `button`, `door`, `portal`, `target`, `traffic_cone`, `tyres`,
  `platform`, `marble`; pickups `coin`, `gem`, `heart`, `key`, `star`; hazard `spikes`
- buildings `house`, `house_tall`, `hut`, `tower`, `windmill`, `castle_wall`, `castle_tower`,
  `bridge`, `barn`, `market_stall`
- characters `hero`, `knight`, `robot`, `wizard`, `skeleton`, `slime`, `bat`, `ghost`, `golem`
- animals `fox`, `cat`, `dog`, `bunny`, `frog`, `bear`, `penguin`, `duck`, `pig`, `panda`,
  `chicken`, `cow`, `sheep`, `fish`
- space `asteroid`, `planet`, `satellite`, `space_station`, `spaceship`
- dungeon `pillar`, `dungeon_floor`, `skeleton`, `torch`, `chest`, `key`, `door`
- winter `snowman`, `ice_block`, `pine`; sea `coral`, `fish`, `boat`
- vehicles `kart`, `car`, `truck`, `boat`, `plane_vehicle`, `spaceship`, `tank`
- farm `wheat`, `carrot`, `pumpkin`, `soil`, `watering_can`, `scarecrow`; tower defence
  `tower_arrow`, `tower_cannon`, `tower_magic`, `creep`; sports `ball`, `goal`, `bowling_pin`,
  `golf_flag`, `golf_hole`, `domino`, `plank`

Characters, animals and vehicles animate by themselves (walk, swim, wheels, wings).

| option | meaning |
|---|---|
| `at` | position; prefabs stand on their base (marble and ball: centre) |
| `rot`, `scale`, `size` | yaw in degrees; `scale` multiplies the model; `size: [w, h, d]` is the size in metres for any prefab (`size: 3` makes the longest side 3 m) |
| `color`, `emissive` | main colour; glow 0..3. Leave it out on level blocks to get grass-topped toy platforms; `"stone"` and `"slate"` are light toy stone tones |
| `tag` / `tags` | `"enemy"` or `["enemy", "flying"]` |
| `body` | `"static"`, `"dynamic"`, `"kinematic"`, `"sensor"`, `"none"` (chosen for you, see below) |
| `mass`, `bounce`, `friction`, `gravity`, `damping`, `lockRotation`, `ccd`, `vel` | physics |
| `control` | a controller, see Controllers; `speed`, `jump` shortcuts |
| `ai` | a behaviour, see AI |
| `health` | hit points (player 3, AI enemies 1 by default) |
| `weapon` | `"sword"` (or `axe`, `club`, `hammer`, `spear`, `dagger`, `staff`; or `{ type, damage, reach, arc, cooldown, knockback }`): on a `topdown` player Space or click swings, hitting everything with health in a 120° arc within 1.6 m for 1 damage with knockback; `e.swing()` swings from script |
| `value` | score for a pickup (default 1) |
| `spin`, `bob` | degrees per second about Y; bob height. On `body: "kinematic"` they move the collider too (spinning bars push the player) |
| `light` | `true` or `{ color, intensity, range }` |
| `label`, `bar` | text above it; health bar above it |
| `life` | destroy after this many seconds |
| `parent` | attach to another entity (moves with it) |
| `shadow`, `outline`, `unlit`, `wind`, `visible` | look flags |
| `glass` | `true` makes the entity tinted see-through glass (refraction, rim, highlight); `color` is the tint |
| `params`, `seed` | prefab parameters, variation seed |

Bodies are chosen for you: `control` makes a controlled body, `ai` makes a kinematic mover,
`pickup`/`coin`/`goal`/`checkpoint`/`hazard`/`trigger`/`zone` tags make sensors, other prefabs are
static solids. Say `body: "dynamic"` for things that should fall and tumble.

```js
g.model("lamp_post", [                              // your own prefab from parts
  { prefab: "cylinder", size: [0.2, 3, 0.2], color: "dimgray" },
  { prefab: "sphere", at: [0, 3.1, 0], scale: 0.5, color: "lightyellow", emissive: 2 },
])
g.spawn("lamp_post", { at: [4, 0, 0] })
```

Model parts take `prefab`, `at`, `rot`, `scale`/`size`, `color`, `emissive`, `name`. Naming a part
`wheel`, `prop`, `rotor`, `turret`, `spin`, `lid` or `door` animates it.

```js
g.scatter(["tree", "pine", "rock", "bush", "flowers"], { count: 120, area: [-60, -60, 60, 60], seed: 4 })
g.scatter({ tree: 3, rock: 1 }, { count: 40, radius: 30, inner: 12 })     // weights, a ring
g.scatter("grass", { count: 200, avoid: ["track", "player", house] })
```

`g.scatter` places decoration with no physics cost, snapped to the ground, with random yaw and
scale (`scale: [0.8, 1.25]`). By default it keeps clear of every solid, mover, the player, the
spawn point and the track; `avoid` replaces that with your list (tags, entities, `"track"`,
`[x0, z0, x1, z1]` boxes, `{x, z, radius}` circles), `clear` adds margin. Returns the entities.

```js
const t = g.track({ shape: "oval", size: 70, width: 12 })   // road, curbs, walls, start line
g.laps(3)                                                   // race to 3 laps, lap HUD
g.spawn("kart", { at: t.grid[0], rot: t.yaw, control: "kart", tag: "player" })
```

A whole race in four lines:

```js
g.world({ sky: "sunset", terrain: "island" })
g.track()                                     // on an island it circles the island
g.race({ laps: 3, rivals: 5, music: "racing" })   // your kart + 5 AI karts, countdown, HUD, results
g.scatter(["palm", "tree", "rock"], { count: 200 })
```

`g.race` options: `laps` (3), `rivals` (5), `kart` (prefab), `color`, `colors`, `scrape` (speed lost per second on the barriers, 0.28), `skill`
(`[min, max]`, 0..1), `countdown` (3), `win` (finish at this place or better to win, 1), `grid`
(player slot, default last), `music`, `rubberBand` (see below). It spawns the karts on the grid (unless you already spawned
a `player`), freezes them until GO, counts laps and positions for everyone, shows lap, lap time,
best lap, position and speed, respawns karts that fall into water or leave the track, adds drift
sparks, boost flames, engine and skid sounds, and ends with a win or lose card that shows the
place and time. Returns `{ player, rivals }`. Playtest bots drive the player's kart by themselves.

Race rivals rubber band (`rubberBand`): when the track has boost pads, a rival ahead of the player eases off 0.6% of its pace per metre of lead, at most 12% (reached 20 m ahead); on a track without pads rivals ahead keep their pace. In both cases a rival more than 6% of a lap behind gains at most 4%. It scales the `skill` you set, so faster skills stay faster. `g.race({ rubberBand: true })` eases rivals with or without pads; `false` removes both the easing and the catch-up, so rivals drive at `skill` whatever the player does.

Boost pads: `g.race({ ..., boosts: 6 })` (or `g.track({ boosts: [0.2, 0.55] })`, lap fractions) lays glowing chevron pads on the centreline, turned along the track, on the straightest stretch near each spot; any kart that drives over one gets a boost with flames, a whoosh and a camera kick. Don't build your own from discs.

`g.track` shapes: `oval`, `circle`, `figure8`, `bean`, `square`, `island`, or `points: [[x, z], ...]`.
By default a track is 9.5 m wide with low barriers, a dirt verge and dense roadside decoration
(`decor: false` turns it off, `decor: 2` doubles it). On land (`terrain`) the sky defaults to `golden`.
Options `size`, `width`, `color`, `walls`, `wallColor`, `closed`, `y`, `decor`, `verge`, `vergeColor`. Returns `{ grid, start,
yaw, length, points }`; `grid` holds 8 starting slots.

## Controllers

```js
g.spawn("hero", { control: "platformer", tag: "player" })
g.spawn("kart", { control: { type: "kart", topSpeed: 30, drift: true }, tag: "player" })
g.spawn("marble", { control: "marble", tag: "player" })
g.spawn("robot", { control: "twinstick", tag: "player" })     // move + aim with mouse, fire
g.spawn("knight", { control: "topdown", tag: "player" })
g.spawn("spaceship", { control: "flyer", tag: "player" })
```

| controller | keys | tuning options |
|---|---|---|
| `platformer` | WASD move (camera-relative), Space jump (hold for higher), Shift run | `speed` 6.5, `jump` 2.4 (metres), `airControl` |
| `kart` | W/S or fire throttle and brake, A/D steer, Shift drift then release for boost | `topSpeed` 24, `accel` 16, `turn` 2.4, `drift` |
| `marble` | WASD roll, Space jump; holding against the roll brakes hard, speed is held near `maxSpeed` even downhill | `torque` 14, `maxSpeed` 14, `jump` 1.4 |
| `twinstick` | WASD move, mouse aim, click fire, Shift dash | `speed` 7.5, `dash` 16 |
| `topdown` | WASD move, E action, Space swing with a `weapon` | `speed` 6.5 |
| `flyer` | W/S climb and dive, A/D steer, Space boost, Shift slow | `speed` 14, `turn` 1.8 |

The camera picks a matching rig. `e.grounded`, `e.speed`, `e.state` read the controller.

## AI

```js
g.spawn("slime", { ai: "chase", tag: "enemy" })                       // chases the player
g.spawn("knight", { ai: { type: "patrol", points: [[0, 0, 0], [8, 0, 0]], wait: 1 }, tag: "enemy" })
g.spawn("bat", { ai: { type: "wander", radius: 6, speed: 3 }, tag: "enemy" })
g.spawn("cannon", { ai: { type: "turret", range: 18, every: 1.5 }, tag: "enemy" })
g.spawn("chicken", { ai: { type: "flee", range: 6 } })
g.spawn("kart", { control: "kart", ai: { type: "racer", skill: 0.8 } })  // drives the track
enemy.ai = "chase"                                                      // change later
```

Types: `chase`, `patrol`, `path` (follows `points` once, `loop: true` to repeat), `wander`,
`turret`, `racer`, `flee`, `follow`. Options: `target` (tag, entity or point; default player),
`speed`, `range` (sight), `stop` (keep distance), `points`, `pingpong`, `wait`, `radius`, `every`
(fire interval), `shot` (prefab), `shotSpeed`, `damage`, `turn`, `skill` (racer 0..1).

## Events

```js
hero.onTouch("coin", (coin) => { g.score += 1 })          // replaces the built-in pickup rule
g.onTouch("player", "lava", (p) => p.damage(1))
door.onLeave("player", () => door.open = false)
g.onDeath("enemy", (e) => g.fx("explosion", e.pos))
hero.onHit((amount, from) => g.shake(0.3))
hero.onLand(() => g.fx("dust", hero.pos))
hero.onJump(() => g.sfx("jump"))
g.onKey("r", () => g.restart())
g.onKeyUp("shift", () => {})
g.onClick((entity, point) => { if (entity) entity.destroy() })
g.onStart(() => g.banner("Go!"))
g.onWin(() => g.sfx("win"))
g.onLose(() => {})
g.onLap((lap, time) => g.banner("Lap " + lap))
g.onUpdate((dt) => { spinner.yaw += 90 * dt })
const h = g.every(2, () => g.spawn("slime", { at: [g.rand(-8, 8), 0, 20], ai: "chase", tag: "enemy" }))
g.after(3, () => g.banner("Hurry!"))
g.off(h)                                                  // remove any handler or timer
```

Touch works between anything that moves (controllers, AI, dynamic bodies, projectiles) and any
tagged entity, solid or not: a static `block` tagged `"button"` fires `onTouch` when the player
stands on it or walks into it. Two static things never touch each other. Use `body: "sensor"` for
zones the player should pass through.

Handlers run at the start of the next step, never in the middle of physics, so spawning or
destroying inside a handler is always safe. `g.every(secs, fn, times)` stops after `times`.

## Game flow

```js
g.score += 10
g.lives = 5; g.health = 3; g.maxHealth = 3
g.countdown(90, () => g.lose("Time's up"))     // shows a timer; g.timeLeft reads it
g.win("You escaped!")                          // end card with time and score, R or click restarts
g.lose("Caught!")
g.restart()
g.state                                        // "title", "playing", "won", "lost"
g.time; g.dt; g.frame
g.lap; g.place                                 // race lap and position
g.rules({ collectAll: true })                  // goal only after every pickup is taken
g.rules({ hazard: false, fall: false })        // turn built-in rules off
g.hud({ score: true, timer: true, scoreLabel: "Gems" })
```

Built-in rules (each off with `g.rules({ name: false })`): `pickup` (collect, score `value`),
`goal` (win), `checkpoint` (respawn point), `hazard` (`hazard`, `enemy` and `bullet` tags hurt the
player, jumping on an enemy kills it), `respawn` (lose a life and respawn, lose at 0 lives),
`fall` (below `killY`). Also `invuln` seconds after a hit, `health` for the player.

## Entities

```js
const e = g.find("enemy")            // first with tag, or nearest to a point: g.find("enemy", hero)
g.all("coin").forEach((c) => c.spin = 180)
g.near(hero, 5, "enemy")             // within 5 m
g.nearest("pickup", hero.pos)
g.count("coin")
g.player                             // the entity tagged player
e.pos = [0, 2, 0]; e.pos.y += 1; e.x = 3
e.vel = [0, 8, 0]; e.push([0, 5, 0]); e.jump(9)
e.yaw = 90; e.lookAt(hero); e.forward
e.scale = 1.5; e.color = "gold"; e.emissive = 1; e.visible = false
e.health; e.damage(1, attacker); e.heal(1); e.kill(); e.destroy()
e.tag("burning"); e.untag("burning"); e.has("enemy"); e.tags
e.dist(hero); e.dirTo(hero)
e.squash(0.4); e.flash("white", 0.15)
e.label = "Boss"; e.bar = true
e.attach(hero, [0, 2, 0]); e.detach()
e.moveTo([0, 4, 0], { time: 1, ease: "backOut" })
e.open = true                        // chests and doors animate their lid
e.shoot(hero, { speed: 20, damage: 1 })   // projectile from the muzzle toward a target or direction
e.alive; e.prefab; e.grounded; e.speed; e.home
e.data.anything = 1                  // your own per-entity state
```

## Tweens

```js
g.tween(e, { y: 3 }, { time: 0.6, ease: "sineInOut", loop: "yoyo" })
e.tween({ scale: 1.4, color: "red" }, { time: 0.2, then: () => e.destroy() })
g.tween(state, { volume: 0 }, 2)           // plain objects work too
```

Properties: `pos`, `x`, `y`, `z`, `move` (relative), `scale`, `rot`, `spin`, `color`, `emissive`,
`action`. Options: `time`, `delay`, `ease`, `loop` (`true`, `"yoyo"`), `then`. Easings:
`linear`, `quadIn`, `quadOut`, `quadInOut`, `cubicIn`, `cubicOut`, `cubicInOut`, `sineIn`,
`sineOut`, `sineInOut`, `backIn`, `backOut`, `elasticOut`, `bounceOut`, `expoOut`, `circOut`.

## Camera

```js
g.camera.follow(hero)                                 // third person, default for walkers
g.camera.chase(kart)                                  // behind a vehicle, FOV kick at speed
g.camera.orbit(castle, { distance: 30, speed: 10 })
g.camera.topdown(hero)                                // pans with the player, never rotates, about 55 degrees down
g.camera.side(hero)                                   // 2.5D side view
g.camera.fixed([0, 10, -15], [0, 0, 0])
g.camera.shake(0.5)
g.camera.yaw; g.camera.mode
```

You usually need no camera line at all: the player's controller picks the rig and framing. Omit
`distance` and `height` unless you need them; the defaults are tuned per controller and far
values make the player tiny. Options: `distance`, `height`, `fov`, `smooth`, `lookAhead`, `turn`
(auto turn behind movement; off by default when following a `topdown` or `twinstick` walker), `yaw`.
The camera works like a spring arm: in front of a wall it rises over the player rather than
closing in, stays at least 1.7 m from the head, fades whatever still blocks the view (it sees
through trees, plants, pickups and small props), never drops below the player's feet, and holds
still and looks down when the player falls off the world; the player respawns behind a short fade.

## Juice, effects and sound

```js
g.shake(0.4)                    // trauma 0..1, decays
g.hitstop(0.08)                 // freeze for impact
g.slowmo(0.3, 1.5)              // time scale, seconds
g.flash("white", 0.2, 0.5)      // screen flash
g.fx("explosion", e.pos)        // also: dust sparkle smoke confetti splash fire embers magic hit
g.fx("fire", torch.pos, { scale: 0.5, color: "orange", count: 30 })   // coin_burst trail skid boost snow rain
g.banner("Wave 2", 2)           // big centre text; leaves heal shockwave debris puff death jump land pickup portal
g.popup(e.pos, "+10", "gold")   // floating text in the world
g.light([0, 3, 0], { color: "orange", intensity: 3, range: 8 })
g.sfx("coin")                   // see g.names("sfx"): jump coin hit hurt explosion shoot win lose ...
g.sfx("hit", { volume: 0.6, pitch: 1.2 })
g.music("upbeat")               // upbeat chiptune cozy lofi racing tense epic spooky boss calm
g.musicIntensity(0.8); g.stopMusic(); g.volume(0.8)
const engine = g.loop("engine"); engine.set({ pitch: 1.4 }); engine.stop()
```

## Screen UI

```js
g.onUpdate(() => {
  g.ui.text("Ammo " + ammo, { at: "top-right", size: 28 })
  g.ui.bar(fuel / 100, { at: "bottom", color: "orange" })
  g.ui.rect({ at: "center", w: 200, h: 4, color: "white", alpha: 0.5 })
})
```

`g.ui.*` is immediate: call it every update. Anchors: `top-left`, `top`, `top-right`, `left`,
`center`, `right`, `bottom-left`, `bottom`, `bottom-right`; `x`, `y` offsets and `size` in pixels
at 720p (scaled with the window).
The score, health, lives, timer, title card and end card are drawn for you (`g.hud` toggles).

## Input

```js
if (g.key("space")) {}          // held: letters, digits, space, shift, enter, escape, tab, arrows
if (g.pressed("e")) {}          // went down this step
g.input                         // { move: [x, y], aim, jump, fire, action, alt, pointer, pointerDown, keys }
const hit = g.ray(hero.pos, hero.forward, 20)   // { entity, point, normal, distance } or null
g.shoot(from, [0, 0, 20], { damage: 1, owner: hero, prefab: "sphere" })
```

Shots hit what they visibly cross: against anything with health on the other side, a target
counts as at least 2 m tall, so a shot fired over a small slime still hits it.

## Random and maths

```js
g.rand(); g.rand(5); g.rand(-3, 3); g.randInt(1, 6); g.pick(["a", "b"]); g.chance(0.2); g.shuffle(list)
g.vec(1, 2, 3); g.add(a, b); g.sub(a, b); g.mul(a, 2); g.len(a); g.dist(a, b); g.distXZ(a, b)
g.norm(a); g.dir(a, b); g.lerp(a, b, 0.5); g.dot(a, b); g.cross(a, b); g.clamp(x, 0, 1)
g.angle(a, b)                   // yaw in degrees from a toward b
g.deg(r); g.rad(d); g.log("x", x)
```

## What the playtester needs

The playtester plays your game with bots and reports whether it can be won, how long it takes,
where players die and what feels off. Help it:

- Tag the controllable character `player`, the win target `goal`, collectables `pickup` (or
  `coin`), things that hurt `hazard` or `enemy`, save points `checkpoint`.
- Say what winning means with `g.goal("...")` (or `g.title(name, { goal })`).
- End the game with `g.win()` / `g.lose()` (or the built-in goal and lives rules), never only
  with a banner.
- Declare the numbers worth tuning: `const jump = g.tune("jump", 2.4, { min: 1.5, max: 4 })`.
  The playtester sweeps them and reports which values make the game best.
- Record what matters: `g.metric("height", hero.y)`, `g.metric("enemies", g.count("enemy"))`.
- The novice bot waits 1.5 to 3.5 s before its first input, as a first-time player reading the controls
  does. If standing still loses (a wall straight ahead, fuel or a timer running out), `check`
  reports `lose_at_start`: start the player facing open space and give the first seconds a grace.
- If winning needs more than walking to the goal, give the bot a hint or a policy:

```js
g.bot({ order: ["key", "door", "goal"] })                 // hints: visit these in order
g.bot((obs) => ({ move: [0, 1], jump: obs.player.y < 1 }))    // or play directly: stick [x, y]
```

## When a game is done

A game is done when `check` has no errors and the last `playtest` has no `too_easy`, `too_hard`,
`stuck`, `lose_at_start` or `goal_overshoot` finding. Those findings describe what a first-time
player meets in the first minute; fix the game (or the tuned values) rather than arguing with them.
Then look at `screenshot` and `clip` once more before `export_web`.

## Gotchas

- Prefabs stand on their base: `at: [0, 0, 0]` puts a tree on the ground at the origin.
- `e.pos` returns a live vector: `e.pos.y += 1` moves the entity. Copy with `[...e.pos]`.
- A destroyed entity is dead: check `e.alive` before using one you stored.
- One `game.js` per game. Top-level code runs once; restart reloads the file from scratch.
- Infinite loops are stopped after 2 s with an error pointing at the line.
