g.title("Bunny Bop", { goal: "Click the bunnies before they eat your carrots. Protect the garden for 60 seconds!" })
g.world({ sky: "day", ground: "grass" })
g.camera.fixed([0, 10, 11.5], [0, 0, 0])

const upTime = g.tune("upTime", 2.5, { min: 0.8, max: 3.5 })      // seconds a bunny stays up before it munches
const startEvery = g.tune("spawnEvery", 1.5, { min: 0.5, max: 2.5 })
const CARROTS = g.tune("carrots", 15, { min: 6, max: 16, step: 1 })
const DURATION = 60

// --- garden ---
g.spawn("soil", { at: [0, 0, 0], params: { size: [13, 0.3, 10] } })
const holes = []
for (const z of [-3, 0.2, 3.4]) for (const x of [-4.2, 0, 4.2]) {
  const p = [x, 0.3, z]
  g.spawn("cylinder", { at: [x, 0.28, z], size: [1.5, 0.06, 1.5], color: "#3a2412", body: "none" })
  holes.push({ pos: p, bunny: null })
}
// carrot bed at the front of the garden
const carrots = []
for (let i = 0; i < CARROTS; i++) {
  const x = -5.6 + i * 11.2 / (CARROTS - 1)
  carrots.push(g.spawn("carrot", { at: [x, 0.3, 5.4], size: 1.3, params: { stage: 3 }, rot: g.rand(0, 360) }))
}
// dressing
for (let x = -7.5; x <= 7.5; x += 3) {
  g.spawn("fence", { at: [x, 0, -5.8] })
}
g.spawn("scarecrow", { at: [-8.5, 0, -2], rot: 30 })
g.spawn("barn", { at: [10, 0, -9], rot: -30 })
g.spawn("watering_can", { at: [8, 0, 4], rot: 40 })
g.scatter(["tree", "bush", "flowers", "pumpkin"], { count: 50, radius: 40, inner: 11 })
g.music("cozy")

// --- game state ---
let eaten = 0
let bopped = 0
let every = startEvery
let next = 0.6

function carrotsLeft() { return carrots.filter(c => c.alive).length }

function popBunny() {
  const free = holes.filter(h => !h.bunny)
  if (!free.length) return
  const h = g.pick(free)
  const b = g.spawn("bunny", { at: [h.pos[0], -1.1, h.pos[2]], size: 1.9, rot: g.rand(-25, 25), body: "kinematic" })
  b.data.hole = h
  b.data.timer = upTime * g.rand(0.85, 1.15) * Math.max(0.7, 1 - g.time / 200)
  b.data.up = false
  h.bunny = b
  g.sfx("pop", { volume: 0.4, pitch: g.rand(1.1, 1.4) })
  g.fx("dust", h.pos)
  b.tween({ y: 0.25 }, { time: 0.18, ease: "backOut", then: () => { if (b.alive) { b.data.up = true; b.tag("target") } } })
}

function hide(b) {
  const h = b.data.hole
  b.untag("target")
  b.data.up = false
  b.data.gone = true
  b.tween({ y: -1.2 }, { time: 0.15, ease: "quadIn", then: () => { b.destroy(); h.bunny = null } })
}

function munch(b) {
  const left = carrots.filter(c => c.alive)
  if (!left.length) return
  const c = g.pick(left)
  g.sfx("harvest", { pitch: 0.8 })
  g.popup(c.pos, "chomp!", "orange")
  g.fx("leaves", c.pos)
  b.squash(0.3)
  c.tween({ scale: 0.01 }, { time: 0.3, ease: "backIn", then: () => c.destroy() })
  eaten++
  g.shake(0.25)
  hide(b)
  if (CARROTS - eaten <= 0) g.after(0.4, () => g.lose("The bunnies ate every carrot!"))
}

g.onClick((e, point) => {
  if (g.state !== "playing") return
  if ((!e || !e.has("target")) && point) {
    // forgiving clicks: bop a bunny whose hole was clicked near
    const near = g.all("target").filter(b => g.distXZ(b.pos, point) < 1.3)
    if (near.length) e = near[0]
  }
  if (!e || !e.has("target") || e.data.gone) { g.sfx("hit", { volume: 0.2, pitch: 0.6 }); return }
  bopped++
  g.score = bopped
  g.sfx("hit", { pitch: g.rand(1.0, 1.3) })
  g.fx("hit", e.pos)
  g.fx("sparkle", [e.x, e.y + 1, e.z])
  g.popup([e.x, e.y + 1.5, e.z], "BOP!", "gold")
  g.hitstop(0.04)
  e.squash(0.5)
  hide(e)
})

g.onUpdate((dt) => {
  if (g.state !== "playing") return
  next -= dt
  if (next <= 0) {
    popBunny()
    if (g.time > 30 && g.chance(0.25)) popBunny()
    every = Math.max(0.75, startEvery - g.time * 0.008)
    next = every * g.rand(0.7, 1.3)
  }
  for (const h of holes) {
    const b = h.bunny
    if (!b || !b.alive || !b.data.up || b.data.gone) continue
    b.data.timer -= dt
    b.yaw += Math.sin(g.time * 12) * 40 * dt
    if (b.data.timer <= 0) munch(b)
  }
  const left = CARROTS - eaten
  g.ui.text("Carrots " + left + " / " + CARROTS, { at: "top-left", y: 50, size: 30, color: left <= 3 ? "tomato" : "orange" })
  g.metric("carrots", left)
})

g.hud({ scoreLabel: "Bopped" })
g.countdown(DURATION, () => g.win("Garden saved! " + (CARROTS - eaten) + " carrots left"))
g.after(0.1, () => g.banner("Bop the bunnies!", 1.5))
g.bot("pointer")
