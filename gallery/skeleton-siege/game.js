g.title("Skeleton Siege", {
  goal: "Defend the castle courtyard: survive 5 waves of skeletons",
  controls: "WASD move, Mouse aim, Click fire, Shift dash",
})
g.world({ sky: "sunset", ground: "#7d8a5a", decor: false, bloom: 0.6 })

const enemySpeed = g.tune("enemy_speed", 3.0, { min: 1, max: 6 })
const waves = g.tune("waves", 5, { min: 2, max: 8 })
const attackEvery = g.tune("attack_every", 1.2, { min: 0.6, max: 2.5 })
const fireRate = g.tune("fire_cooldown", 0.16, { min: 0.08, max: 0.4 })

const player = g.spawn("robot", { at: [0, 0, -3], control: "twinstick", tag: "player", health: 6 })
g.maxHealth = 6

// --- Courtyard: stone floor, walls with four gates, corner towers ---
g.spawn("block", { at: [0, -0.05, 0], size: [32, 0.1, 32], color: "slate" })
const W = 16
for (const s of [-1, 1]) {
  for (const o of [-13, -7, 7, 13]) {
    g.spawn("castle_wall", { at: [o, 0, s * W], size: 6 })              // north/south
    g.spawn("castle_wall", { at: [s * W, 0, o], size: 6, rot: 90 })     // east/west
  }
}
for (const [x, z] of [[-W, -W], [W, -W], [-W, W], [W, W]]) {
  g.spawn("castle_tower", { at: [x, 0, z], params: { roof_color: "darkred" } })
  // solid buttress so nobody wedges into the tower corner
  g.spawn("block", { at: [x, 0, z], size: [18, 2.2, 11.3], rot: (Math.sign(x) === Math.sign(z) ? 45 : -45) * Math.sign(x), color: "#b89a7a" })
}
// iron portcullis gates (closed; skeletons rise from the gateways)
for (const s of [-1, 1]) {
  g.spawn("block", { at: [0, 0, s * W], size: [8, 3.6, 0.4], color: "#3a3a40" })
  g.spawn("block", { at: [s * W, 0, 0], size: [0.4, 3.6, 8], color: "#3a3a40" })
}
// gate torches
for (const [x, z] of [[-4.5, W - 1.2], [4.5, W - 1.2], [-4.5, 1.2 - W], [4.5, 1.2 - W], [W - 1.2, -4.5], [W - 1.2, 4.5], [1.2 - W, -4.5], [1.2 - W, 4.5]]) {
  g.spawn("torch", { at: [x, 0, z], body: "none", light: { color: "orange", intensity: 2, range: 8 } })
}

// --- Courtyard props for cover ---
g.spawn("well", { at: [0, 0, 4] })
for (const [x, z] of [[-8, 6], [8, -7], [-7, -8], [9, 8]]) g.spawn("crate", { at: [x, 0, z] })
for (const [x, z] of [[-4, 9], [5, -9], [9, 4], [-9, -4]]) g.spawn("barrel", { at: [x, 0, z] })
g.spawn("market_stall", { at: [-6, 0, 1], rot: 90 })
g.spawn("market_stall", { at: [6, 0, -1], rot: -90 })

// Outside scenery
g.scatter(["pine", "tree", "rock", "bush"], { count: 90, radius: 60, inner: 24, seed: 3 })

// --- Shooting ---
let cooldown = 0
g.onUpdate((dt) => {
  cooldown -= dt
  if (g.input.fire && cooldown <= 0) {
    player.shoot(undefined, { speed: 24, damage: 1 })
    g.sfx("shoot", { volume: 0.4 })
    cooldown = fireRate
  }
  g.ui.text("Wave " + wave + " / " + waves + "   Skeletons " + g.count("enemy"), { at: "bottom", size: 26, y: -30 })
  g.metric("enemies", g.count("enemy"))
  // the walls are slippery with moss: sliding along them nudges you back into the yard
  if (player.alive && (Math.abs(player.x) > 13 || Math.abs(player.z) > 13)) {
    player.push([-Math.sign(player.x) * (Math.abs(player.x) > 13 ? 18 : 0) * dt, 0, -Math.sign(player.z) * (Math.abs(player.z) > 13 ? 18 : 0) * dt])
  }
  // skeleton sword attacks
  for (const s of g.all("enemy")) {
    if (s.y > 0.3) s.y = 0.05            // no climbing on each other's skulls
    s.data.cd = (s.data.cd ?? 0.6) - dt
    if (s.data.cd <= 0 && s.dist(player) < 1.6) {
      s.data.cd = attackEvery
      s.lookAt(player)
      g.sfx("swing", { volume: 0.5 })
      player.damage(1, s)
    }
  }
})

// Skeletons that snag on props climb out of the ground at another gate
g.every(2, () => {
  for (const s of g.all("enemy")) {
    const last = s.data.last
    s.data.last = [s.x, s.z]
    if (!last || s.dist(player) < 2.5) continue
    if (Math.hypot(s.x - last[0], s.z - last[1]) < 0.6) {
      const [gx, gz] = g.pick(gates)
      g.fx("smoke", s.pos, { scale: 0.5 })
      s.pos = [gx, 0, gz]
      s.data.last = null
    }
  }
})

// --- Waves of skeletons through the gates ---
const gates = [[0, 13.5], [0, -13.5], [13.5, 0], [-13.5, 0]]
let wave = 0
let pending = 0
function spawnWave() {
  wave++
  const n = 3 + wave * 2
  g.banner(wave === waves ? "Final wave!" : "Wave " + wave, 2)
  g.sfx("alarm", { volume: 0.5 })
  pending = n
  for (let i = 0; i < n; i++) {
    g.after(i * 0.6, () => {
      pending--
      if (g.state !== "playing") return
      const [gx, gz] = gates[i % gates.length]
      const j = g.rand(-2, 2)
      const at = gx === 0 ? [j, 0, gz] : [gx, 0, j]
      g.fx("smoke", at, { scale: 0.6 })
      g.spawn("skeleton", {
        at, tag: "enemy", health: wave >= 4 ? 3 : 2, bar: true,
        ai: { type: "chase", speed: enemySpeed + wave * 0.15 },
      })
    })
  }
}
g.after(2.5, spawnWave)

let spawning = false
g.onDeath("enemy", (e) => {
  g.fx("debris", e.pos, { color: "ivory" })
  g.sfx("hit")
  g.shake(0.15)
  g.score += 10
  if (g.chance(0.12)) g.spawn("heart", { at: [e.pos.x, 0.6, e.pos.z], tag: "pickup", spin: 90, bob: 0.2, life: 10 })
  // wait for every skeleton of this wave to have spawned
  if (g.count("enemy") > 0 || spawning || pending > 0) return
  if (wave < waves) {
    spawning = true
    g.after(2, () => { spawning = false; spawnWave() })
  } else g.win("The castle stands!")
})

player.onTouch("heart", (h) => { player.heal(1); g.popup(h.pos, "+1", "red"); g.sfx("coin"); h.destroy() })
player.onHit(() => g.shake(0.3))

g.music("epic")
