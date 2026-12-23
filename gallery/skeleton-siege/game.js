// Skeleton Siege: a little robot holds the castle courtyard against waves of skeletons.
g.title("Skeleton Siege", { goal: "Survive all 5 waves of skeletons storming the courtyard" })
g.world({ sky: "sunset", ground: "#7a7466", fog: 0.25, decor: false, bloom: 0.4 })

const WAVES = g.tune("waves", 5, { min: 3, max: 8 })
const BASE = g.tune("wave_size", 6, { min: 3, max: 10 })
const SKEL_SPEED = g.tune("skeleton_speed", 3.2, { min: 1.5, max: 4.5 })
const H = 15 // courtyard half size

// ---- Castle courtyard ----
g.spawn("block", { at: [0, -0.05, 0], size: [2 * H, 0.1, 2 * H], color: "slate" })
for (const s of [-1, 1]) {
  for (const x of [-12, -6, 6, 12]) {
    g.spawn("castle_wall", { at: [x, 0, s * H], size: [6, 4.1, 1.7] })
    g.spawn("castle_wall", { at: [s * H, 0, x], size: [6, 4.1, 1.7], rot: 90 })
  }
}
for (const [x, z] of [[-H - 1.5, -H - 1.5], [H + 1.5, -H - 1.5], [-H - 1.5, H + 1.5], [H + 1.5, H + 1.5]]) g.spawn("castle_tower", { at: [x, 0, z] })
// invisible buffer along the south wall so the camera behind the robot never ends up inside it
for (const s of [-1, 1]) g.spawn("block", { at: [s * 9, 0, -H + 1.6], size: [12, 2, 1.6], visible: false })
// the gates are barred from outside: invisible stops keep the robot in the courtyard
g.spawn("block", { at: [0, 0, H], size: [6, 3, 1.7], visible: false })
g.spawn("block", { at: [0, 0, -H + 0.4], size: [6, 3, 2.4], visible: false })
g.spawn("block", { at: [H, 0, 0], size: [1.7, 3, 6], visible: false })
g.spawn("block", { at: [-H, 0, 0], size: [1.7, 3, 6], visible: false })
// gate pillars with torches
const GATES = [[0, H - 1.8], [0, -H + 3.2], [H - 1.8, 0], [-H + 1.8, 0]]
for (const [gx, gz] of GATES) {
  const along = gx === 0 ? [1, 0] : [0, 1]
  for (const s of [-1, 1]) {
    const px = Math.sign(gx) * (H + 1.2) + along[0] * s * 3.4
    const pz = Math.sign(gz) * (H + 1.2) + along[1] * s * 3.4
    g.spawn("torch", { at: [px, 0, pz], light: { color: "orange", range: 7 } })
  }
}
// courtyard dressing: well in the middle-ish, crates and barrels as cover
g.spawn("well", { at: [-5, 0, -5] })
g.spawn("market_stall", { at: [7, 0, -8], rot: 20 })
for (const [x, z] of [[5, 5], [5.9, 5.4], [-8, 6], [9, 9], [-10, -10]]) g.spawn("crate", { at: [x, 0, z] })
for (const [x, z] of [[-7, 7.2], [10, -3], [-11, 2]]) g.spawn("barrel", { at: [x, 0, z] })
g.spawn("cannon", { at: [-11, 0, 11], rot: 135 })
g.spawn("cannon", { at: [11, 0, 11], rot: -135 })
g.scatter(["pine", "dead_tree", "rock"], { count: 70, radius: 60, inner: 22, seed: 3 })

// ---- The robot ----
const hero = g.spawn("robot", { at: [0, 0, 0], control: "twinstick", tag: "player" })
g.health = 6
g.camera.topdown(hero, { distance: 16 })
const MAX_HP = 6
const FIRE_RATE = g.tune("fire_rate", 0.18, { min: 0.08, max: 0.4 })
let cooldown = 0
g.onUpdate((dt) => {
  cooldown -= dt
  if (g.state !== "playing" || !g.input.fire || cooldown > 0) return
  cooldown = FIRE_RATE
  const a = hero.yaw * Math.PI / 180
  const dx = Math.sin(a), dz = Math.cos(a)
  hero.shoot([dx, 0, dz], { speed: 24, damage: 1 })
  g.sfx("laser", { volume: 0.35, pitch: g.rand(0.9, 1.1) })
})

// ---- Waves ----
let wave = 0
let toSpawn = 0
let spawnTimer = 0
let between = 3 // seconds until first wave
g.hud({ score: true, scoreLabel: "Bones" })

function startWave() {
  wave += 1
  toSpawn = Math.round(BASE + (wave - 1) * 4)
  spawnTimer = 0
  g.banner(wave === WAVES ? "Final wave!" : "Wave " + wave, 2)
  g.sfx("alarm", { volume: 0.6 })
  g.musicIntensity(0.4 + wave / WAVES * 0.6)
}

function spawnSkeleton() {
  // never pop a skeleton out right on top of the robot
  const open = GATES.filter(([x, z]) => g.distXZ([x, 0, z], hero.pos) > 4)
  const [gx, gz] = g.pick(open.length ? open : GATES)
  const big = wave >= 3 && g.chance(0.15 + wave * 0.05)
  const sk = g.spawn("skeleton", {
    at: [gx + g.rand(-1.5, 1.5) * (gx === 0 ? 1 : 0), 0, gz + g.rand(-1.5, 1.5) * (gz === 0 ? 1 : 0)],
    ai: { type: "chase", speed: big ? SKEL_SPEED * 0.75 : SKEL_SPEED + wave * 0.15 },
    tag: "enemy",
    health: big ? 4 : 1 + (wave >= 4 ? 1 : 0),
    scale: big ? 1.5 : 1,
    bar: big,
  })
  sk.data.big = big
  g.fx("puff", sk.pos, { color: "#9a9a9a" })
}

g.onUpdate((dt) => {
  if (g.state !== "playing") return
  if (toSpawn > 0) {
    spawnTimer -= dt
    if (spawnTimer <= 0) {
      spawnSkeleton()
      toSpawn -= 1
      spawnTimer = Math.max(0.5, 1.4 - wave * 0.15)
    }
  } else if (g.count("enemy") === 0) {
    if (wave >= WAVES) {
      g.win("The courtyard holds!")
      return
    }
    if (between <= 0) between = wave === 0 ? 3 : 4
    between -= dt
    if (between <= 0.001) startWave()
    else if (wave > 0) g.ui.text("Next wave in " + Math.ceil(between), { at: "top", y: 60, size: 26 })
  }
  g.ui.text("Wave " + Math.max(wave, 1) + " / " + WAVES + "   Skeletons " + (g.count("enemy") + toSpawn),
    { at: "top", y: 14, size: 26 })
  g.metric("wave", wave)
  g.metric("enemies", g.count("enemy"))
})

// skeletons snagged on cover (or squeezed outside the walls) climb back in through a gate
g.every(2, () => {
  for (const e of g.all("enemy")) {
    const p = e.pos
    const outside = Math.abs(p.x) > H - 0.5 || Math.abs(p.z) > H - 0.5
    const last = e.data.last
    const stuck = last && g.distXZ(last, p) < 0.4 && e.dist(hero) > 2
    e.data.last = [p.x, 0, p.z]
    if (outside || stuck) {
      const [gx, gz] = g.pick(GATES)
      e.pos = [gx, 0, gz]
      e.data.last = null
      g.fx("puff", e.pos, { color: "#9a9a9a" })
    }
  }
})

g.onDeath("enemy", (e) => {
  g.score += e.data.big ? 5 : 1
  g.fx("debris", e.pos, { color: "#f4f0e0" })
  g.sfx("hit", { pitch: 0.8 })
  g.shake(0.15)
  if (g.chance(0.08) && g.health < MAX_HP) {
    g.spawn("heart", { at: [e.pos.x, 0.8, e.pos.z], tag: "pickup", spin: 120, bob: 0.2, life: 10 })
  }
})
hero.onTouch("heart", (h) => { h.destroy(); g.health = Math.min(MAX_HP, g.health + 1); g.sfx("heal"); g.fx("heal", hero.pos) })
hero.onHit(() => { g.shake(0.35); g.flash("red", 0.15, 0.3) })

g.music("epic")
