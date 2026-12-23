g.title("Red Canyon Run", { goal: "Pilot your plane through the rings down the canyon and reach the green finish ring" })
g.world({
  sky: "sunset", ground: "#b4502f", groundSize: 900, backdrop: false, decor: false,
  fog: 0.35, fogColor: "#e0825a", sunColor: "#ffb070", bloom: 0.6, saturation: 1.15,
})

const RINGS = g.tune("rings", 14, { min: 8, max: 20 })
const SPACING = 38
const width = g.tune("canyon_width", 24, { min: 16, max: 40 })   // half-width of the canyon floor

// Canyon centre line winds along +Z
const cx = z => Math.sin(z * 0.011) * 30 + Math.sin(z * 0.027) * 10
const ringAt = i => {
  const z = 40 + i * SPACING
  return [cx(z), 16 + Math.sin(i * 1.3) * 6, z]
}

const plane = g.spawn("plane_vehicle", { at: [cx(-30), 18, -30], control: "flyer", tag: "player" })

// Canyon walls: chains of tall red mesas and spires on both sides
const endZ = 40 + RINGS * SPACING + 60
for (let z = -80; z < endZ; z += 14) {
  for (const side of [-1, 1]) {
    const x = cx(z) + side * (width + g.rand(18, 24))
    g.spawn("mesa", {
      body: "none",
      at: [x, 0, z + g.rand(-3, 3)],
      size: g.rand(44, 54),
      color: g.pick(["#a8442a", "#b8532f", "#9c3b24", "#c0603a"]),
      seed: Math.floor(g.rand(1, 999)),
      rot: g.rand(0, 360),
    })
  }
}
// Outer ridges for depth
for (let z = -80; z < endZ; z += 30) {
  for (const side of [-1, 1]) {
    g.spawn("mesa", { at: [cx(z) + side * (width + g.rand(45, 70)), 0, z], size: g.rand(50, 70), color: "#8f3a24", seed: Math.floor(g.rand(1, 999)), body: "none" })
  }
}
// Floor dressing
g.scatter({ cactus: 2, rock: 3, dead_tree: 1, rock_flat: 2, rock_tall: 1 }, { count: 160, area: [-90, -60, 90, endZ], seed: 7 })

// Rings
for (let i = 0; i < RINGS; i++) {
  g.spawn("torus", { at: ringAt(i), params: { size: [8, 0.6, 8], thickness: 0.3 }, rot: [90, 0, 0], color: "gold", glow: 0.8, tag: ["ring", "trigger"] })
}
g.spawn("torus", { at: ringAt(RINGS), params: { size: [11, 0.8, 11], thickness: 0.45 }, rot: [90, 0, 0], color: "lime", glow: 1, tag: "goal" })

const passed = new Set()
g.onTouch("player", "ring", (p, ring) => {
  if (passed.has(ring.id)) return
  passed.add(ring.id)
  g.score += 1
  ring.tween({ scale: 1.6, color: "white" }, { time: 0.35, then: () => ring.destroy() })
  g.sfx("gem", { pitch: 1 + passed.size * 0.06 })
  g.fx("sparkle", ring.pos)
  fuel = Math.min(FUEL_MAX, fuel + RING_FUEL)
  g.popup(ring.pos, "+fuel", "gold")
})

const FUEL_MAX = g.tune("fuel", 16, { min: 10, max: 30 })
const RING_FUEL = g.tune("ring_fuel", 3.5, { min: 2, max: 8 })
let fuel = FUEL_MAX
// Canyon walls: drifting too far from the centre line scrapes the rock
let scrapeCool = 0
const LIMIT = width - 3
g.onUpdate((dt) => {
  scrapeCool -= dt
  if (g.state !== "playing") return
  const p = plane
  const off = p.x - cx(p.z)
  if (Math.abs(off) > LIMIT) {
    p.x = cx(p.z) + Math.sign(off) * LIMIT
    if (scrapeCool <= 0) {
      scrapeCool = 0.6
      fuel -= 2
      g.shake(0.4)
      g.sfx("hit")
      g.fx("debris", p.pos)
      g.popup(p.pos, "-fuel", "red")
    }
  }
  if (p.y > 30) p.y = 30
})
g.hud({ scoreLabel: "Rings" })
g.onUpdate((dt) => {
  if (g.state !== "playing") return
  fuel -= dt
  g.ui.text("FUEL", { at: "bottom", y: -40, size: 20 })
  g.ui.bar(Math.max(0, fuel) / FUEL_MAX, { at: "bottom", color: fuel < 8 ? "red" : "orange" })
  if (fuel <= 0) g.lose("Out of fuel")
})
g.onStart(() => g.banner("Follow the canyon!", 2))
g.onWin(() => g.banner(passed.size + " / " + RINGS + " rings"))
g.music("epic")
g.metric("rings", () => passed.size)
