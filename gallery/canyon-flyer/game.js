g.title("Canyon Ringrunner", {
  goal: "Fly through at least 3 of every 4 golden rings, dodge the rock spires, and cross the green finish ring",
})
g.world({
  sky: "sunset",
  ground: "#b5532e",
  backdrop: "desert",
  fog: 0.35,
  fogColor: "#e07a4a",
  sunColor: "#ffb070",
  bloom: 0.6,
  decor: false,
})

const ringCount = g.tune("rings", 12, { min: 6, max: 20 })
const spacing = g.tune("spacing", 38, { min: 25, max: 60 })
const sway = g.tune("sway", 22, { min: 4, max: 28 })
const timeLimit = g.tune("time", 60, { min: 40, max: 120 })

// winding canyon centreline
const center = (z) => Math.sin(z * 0.012) * sway + Math.sin(z * 0.031) * sway * 0.35
const path = (i) => {
  const z = i * spacing
  return [center(z), 16 + Math.sin(i * 0.8) * 4, z]
}

const plane = g.spawn("plane_vehicle", { at: [center(-50), 18, -50], control: "flyer", tag: "player" })

// golden rings
for (let i = 0; i < ringCount; i++) {
  g.spawn("torus", {
    at: path(i), params: { size: [9, 0.6, 9], thickness: 0.35 },
    rot: [90, 0, 0], color: "gold", emissive: 0.8, tag: ["ring", "trigger"],
  })
}
const finishPos = path(ringCount)
g.spawn("torus", {
  at: finishPos, params: { size: [12, 0.8, 12], thickness: 0.5 },
  rot: [90, 0, 0], color: "lime", emissive: 1, tag: "goal",
})

// canyon walls: rows of mesas and spires on both sides of the winding path
const endZ = finishPos[2] + 80
for (let z = -90; z < endZ; z += 16) {
  const c = center(z)
  for (const side of [-1, 1]) {
    const off = 34 + g.rand(0, 8)
    g.spawn("mesa", {
      at: [c + side * off, 0, z + g.rand(-4, 4)],
      size: g.rand(34, 46),
      seed: g.randInt(1, 999),
      rot: g.rand(0, 360),
    })
    if (g.chance(0.5)) {
      g.spawn("rock_tall", { at: [c + side * (off - 14), 0, z + g.rand(-6, 6)], size: g.rand(8, 16), color: "#a0482a" })
    }
  }
}
// sandstone spires rising from the canyon floor between rings: clip one and you lose a life
const spireOffset = g.tune("spireOffset", 3, { min: 3, max: 14 })
for (let i = 1; i < ringCount; i++) {
  const a = path(i - 1), b = path(i)
  const mid = [(a[0] + b[0]) / 2, 0, (a[2] + b[2]) / 2]
  const side = i % 2 ? 1 : -1
  g.spawn("rock_tall", {
    at: [mid[0] + side * spireOffset, 0, mid[2]], size: [5, 26, 5],
    color: "#8e3b22", tag: "hazard", body: "static",
  })
}
g.lives = 3

// an arch at the start to fly under, and one before the finish
g.spawn("arch_rock", { at: [center(-15), 0, -15], size: 40, color: "#b8562f" })

// canyon floor dressing
g.scatter({ cactus: 2, rock: 3, dead_tree: 1, rock_flat: 2 }, {
  count: 160, area: [-60, -90, 60, endZ], seed: 7,
  avoid: ["player", "ring", "goal"],
})

const passed = new Set()
g.onTouch("player", "ring", (p, ring) => {
  if (passed.has(ring.id)) return
  passed.add(ring.id)
  g.score += 1
  ring.color = "orange"
  ring.emissive = 0.2
  g.sfx("gem", { pitch: 1 + passed.size * 0.06 })
  g.sfx("whoosh", { volume: 0.5 })
  g.fx("sparkle", ring.pos)
  g.popup(ring.pos, "+1", "gold")
})
// crossing the finish line counts if you are anywhere near the green ring; flying wide past it ends the run
g.onUpdate(() => {
  if (g.state !== "playing" || plane.z < finishPos[2]) return
  const off = Math.hypot(plane.x - finishPos[0], plane.y - finishPos[1])
  const need = Math.ceil(ringCount * 0.75)
  if (off < 18 && g.score < need) g.lose("Only " + g.score + " rings, you needed " + need)
  else if (off < 18) g.win("Canyon cleared! " + g.score + " / " + ringCount + " rings")
  else g.lose("You missed the finish ring")
})
g.onWin(() => g.fx("confetti", plane.pos))
g.hud({ scoreLabel: "Rings" })
g.countdown(timeLimit, () => g.lose("Out of time"))
g.music("epic")
g.bot({ order: ["ring", "goal"] })
