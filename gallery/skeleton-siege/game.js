// Skeleton Siege: a little robot defends the castle banner from waves of skeletons.
g.title("Skeleton Siege", { goal: "Survive 5 waves of skeletons and keep the castle banner standing" })
g.world({ sky: "sunset", ground: "grass", fog: 0.25, decor: false, bloom: 0.6 })

const enemySpeed = g.tune("enemy_speed", 2.0, { min: 1, max: 6 })
const fireRate = g.tune("fire_cooldown", 0.16, { min: 0.08, max: 0.4 })
const waves = g.tune("waves", 5, { min: 2, max: 8 })
const bannerMax = g.tune("banner_health", 15, { min: 3, max: 30 })

const H = 15 // courtyard half size
const GATE = 2.2 // half width of each gate

// --- Courtyard -------------------------------------------------------------
g.spawn("block", { at: [0, -0.05, 0], size: [2 * H, 0.1, 2 * H], color: "slate", body: "none" })
const segLen = H - GATE
for (const s of [-1, 1]) {
  // north/south walls (along x)
  for (const side of [-1, 1]) {
    g.spawn("castle_wall", { at: [side * (GATE + segLen / 2), 0, s * H], size: [segLen, 4, 1.7] })
    g.spawn("castle_wall", { at: [s * H, 0, side * (GATE + segLen / 2)], size: [segLen, 4, 1.7], rot: 90 })
  }
}
for (const [x, z] of [[-H, -H], [H, -H], [-H, H], [H, H]]) {
  g.spawn("castle_tower", { at: [x, 0, z], size: [4.2, 10.6, 4.1], params: { roof_color: "crimson" } })
}
// gate torches
const gates = [[0, -H + 0.8], [0, H - 0.8], [-H + 0.8, 0], [H - 0.8, 0]]
for (const [x, z] of [[GATE + 0.6, H - 1.2], [-GATE - 0.6, H - 1.2], [GATE + 0.6, -H + 1.2], [-GATE - 0.6, -H + 1.2],
                      [H - 1.2, GATE + 0.6], [H - 1.2, -GATE - 0.6], [-H + 1.2, GATE + 0.6], [-H + 1.2, -GATE - 0.6]]) {
  g.spawn("torch", { at: [x, 0, z], light: { color: "orange", range: 7 } })
}
// cover inside the yard
for (const [x, z] of [[-7, 6], [7, -6], [6, 7], [-6, -7]]) g.spawn("crate", { at: [x, 0, z] })
for (const [x, z] of [[-9, -2], [9, 2], [2, 9], [-2, -9]]) g.spawn("barrel", { at: [x, 0, z] })
g.spawn("market_stall", { at: [-10, 0, 10], rot: 45 })
g.spawn("well", { at: [10, 0, -10] })
// outside dressing
g.scatter({ pine: 3, dead_tree: 1, rock: 2 }, { count: 70, radius: 60, inner: 24, seed: 3 })

// --- The banner to defend --------------------------------------------------
const banner = g.spawn("flag", { at: [0, 0, 0], size: 3.4, params: { color: "blue" }, body: "none" })
g.light([0, 3, 0], { color: "sky", intensity: 2, range: 6 })
let bannerHP = bannerMax

// --- Player ----------------------------------------------------------------
const player = g.spawn("robot", { at: [0, 0, -3], control: "twinstick", tag: "player", health: 5 })
g.camera.topdown(player, { distance: 8, height: 10.5 })

let cooldown = 0
g.onUpdate((dt) => {
  if (g.state !== "playing") return
  cooldown -= dt
  // the robot stays inside the courtyard (gates are for skeletons)
  const lim = H - 2
  if (player.x > lim) player.x = lim
  if (player.x < -lim) player.x = -lim
  if (player.z > lim) player.z = lim
  if (player.z < -lim) player.z = -lim
  if (g.input.fire && cooldown <= 0) { player.shoot(); cooldown = fireRate }

  // skeletons that reach the banner hack at it
  for (const s of g.all("enemy")) {
    s.data.cd = (s.data.cd || 0) - dt
    if (s.dist(banner) < 1.9 && s.data.cd <= 0) {
      s.data.cd = 1.2
      bannerHP -= 1
      banner.flash("red", 0.15)
      g.sfx("hit", { pitch: 0.7 })
      g.fx("debris", banner.pos, { scale: 0.5 })
      g.shake(0.2)
      if (bannerHP <= 0) { g.fx("explosion", banner.pos); g.lose("The banner has fallen!") }
    }
  }

  g.ui.text("Wave " + wave + " / " + waves, { at: "top", size: 30, y: 10 })
  g.ui.text("Banner", { at: "bottom", size: 20, y: -40 })
  g.ui.bar(Math.max(0, bannerHP) / bannerMax, { at: "bottom", color: bannerHP > bannerMax * 0.3 ? "blue" : "crimson" })
  g.metric("banner", bannerHP)
  g.metric("skeletons", g.count("enemy"))
})

// --- Waves -----------------------------------------------------------------
let wave = 0
let pending = 0
function spawnSkeleton(i) {
  const [gx, gz] = gates[i % 4]
  const big = wave >= 3 && i % 5 === 4
  const goBanner = i % 3 === 1
  g.spawn("skeleton", {
    at: [gx + (gx === 0 ? g.rand(-1, 1) : 0), 0, gz + (gz === 0 ? g.rand(-1, 1) : 0)],
    size: big ? 2.4 : 1.7,
    tag: "enemy",
    health: big ? 4 : 2,
    bar: big,
    params: { variant: big ? 2 : i % 3 === 0 ? 1 : 0 },
    ai: { type: "chase", speed: enemySpeed * (big ? 0.7 : 1) + wave * 0.15, range: 60, target: goBanner ? banner : player },
  })
  g.fx("smoke", [gx, 0.5, gz], { scale: 0.6 })
  pending--
}
function spawnWave() {
  wave++
  const n = 3 + Math.round(wave * 1.5)
  pending = n
  g.banner("Wave " + wave, 2)
  g.sfx("alarm")
  for (let i = 0; i < n; i++) g.after(0.6 + i * Math.max(0.35, 1.1 - wave * 0.12), () => spawnSkeleton(i))
}
g.after(1.5, spawnWave)

g.onDeath("enemy", (e) => {
  g.score += e.scale > 1.2 ? 5 : 1
  g.fx("debris", e.pos, { color: "white" })
  g.sfx("explosion", { volume: 0.4, pitch: 1.6 })
  if (g.chance(0.12)) g.spawn("heart", { at: [e.pos.x, 0.6, e.pos.z], tag: "heart", body: "sensor", bob: 0.2, spin: 90, life: 12 })
  if (g.count("enemy") > 0 || pending > 0) return
  if (wave < waves) {
    bannerHP = Math.min(bannerMax, bannerHP + 4)
    g.after(2.5, spawnWave)
  } else g.win("The castle stands!")
})
g.onTouch("player", "heart", (p, h) => { player.heal(1); g.sfx("powerup"); h.destroy() })

g.music("epic")
