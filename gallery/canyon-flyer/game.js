g.title("Canyon Flyer", { goal: "Fly through every ring in the red canyon and reach the finish before sunset fades" })
g.world({
  sky: "sunset", ground: "#b5462a", backdrop: "desert", decor: false,
  fog: 0.35, fogColor: "#f08a5a", sunColor: "#ffb070", bloom: 0.6, saturation: 1.15, vignette: 0.3,
})
g.music("epic")

const RINGS = g.tune("rings", 14, { min: 8, max: 20 })
const TIME = g.tune("time", 26, { min: 20, max: 80 })
const BONUS = g.tune("bonus", 2.5, { min: 1, max: 5 })
const RING_SIZE = g.tune("ring_size", 9, { min: 6, max: 14 })
const SPACING = 42

// Canyon centreline winds left and right; rings follow it.
const cx = z => Math.sin(z * 0.012) * 26 + Math.sin(z * 0.031) * 8
const ringPos = i => {
  const z = i * SPACING
  return [cx(z), 14 + Math.sin(i * 1.3) * 5, z]
}

const plane = g.spawn("plane_vehicle", { at: [cx(-50), 16, -50], control: "flyer", tag: "player" })

// Canyon walls: rows of mesas on both sides of the centreline.
const reds = ["#a63a22", "#b84a2a", "#9a3320", "#c25a32", "#8e2e1c"]
const length = (RINGS + 2) * SPACING
for (let z = -90; z < length + 60; z += 18) {
  for (const side of [-1, 1]) {
    const w = g.rand(22, 34), h = g.rand(26, 44)
    const x = cx(z) + side * (34 + g.rand(0, 8))
    g.spawn("mesa", { at: [x + side * w * 0.3, 0, z + g.rand(-4, 4)], size: [w, h, g.rand(20, 30)], color: g.pick(reds), seed: Math.floor(g.rand(1, 999)) })
  }
}

// Rings
for (let i = 0; i < RINGS; i++) {
  g.spawn("torus", { at: ringPos(i), params: { size: [RING_SIZE, 0.6, RING_SIZE], thickness: 0.35 }, rot: [90, 0, 0], color: "gold", glow: 0.8, tag: ["ring", "trigger"] })
}
// Rock spires standing in the canyon between rings: clip one and you lose a life.
const SPIRE_OFFSET = g.tune("spire_offset", 7, { min: 3, max: 14 })
for (let i = 1; i < RINGS; i++) {
  const a = ringPos(i - 1), b = ringPos(i)
  const side = i % 2 ? 1 : -1
  g.spawn("rock_tall", { at: [(a[0] + b[0]) / 2 + side * SPIRE_OFFSET, 0, (a[2] + b[2]) / 2], size: [5, 34, 5], color: g.pick(reds), tag: "hazard", body: "static" })
}
g.lives = 3

const fin = ringPos(RINGS)
g.spawn("torus", { at: fin, params: { size: [RING_SIZE + 3, 0.8, RING_SIZE + 3], thickness: 0.5 }, rot: [90, 0, 0], color: "lime", glow: 1, tag: "goal" })
g.spawn("arch_rock", { at: [fin[0], 0, fin[2] + 8], size: [44, 30, 10], color: "#b04a2a" })

// Canyon floor dressing
g.scatter(["rock_tall", "rock", "cactus", "dead_tree", "boulder", "rock_flat"], {
  count: 220, area: [-80, -90, 80, length + 60], scale: [1, 3], avoid: [],
})

const passed = new Set()
g.onTouch("player", "ring", (p, ring) => {
  if (passed.has(ring.id)) return
  passed.add(ring.id)
  g.score += 1
  ring.color = "orange"
  ring.emissive = 0.2
  g.sfx("gem", { pitch: 1 + passed.size * 0.05 })
  g.fx("sparkle", ring.pos, { color: "gold" })
  g.popup(ring.pos, "+" + BONUS + "s", "gold")
  timeLeft += BONUS
})
g.hud({ score: false })
g.metric("rings", () => passed.size)
let timeLeft = TIME
g.onUpdate((dt) => {
  if (g.state !== "playing") return
  timeLeft -= dt
  if (timeLeft <= 0) { timeLeft = 0; g.lose("The sun has set") }
  g.ui.text("Daylight " + timeLeft.toFixed(1) + "s", { at: "top", size: 34, color: timeLeft < 8 ? "tomato" : "white" })
  g.ui.text("Rings " + passed.size + " / " + RINGS, { at: "top-left", y: 40, size: 26 })
})
g.bot({ order: ["ring", "goal"] })
