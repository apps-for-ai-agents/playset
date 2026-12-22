g.title("Ring Run", { goal: "Fly through the golden rings to the finish" })
g.world({ terrain: "island" })
const plane = g.spawn("plane_vehicle", { at: [0, 20, -45], control: "flyer", tag: "player" })
const path = i => [Math.sin(i * 0.55) * 18, 20 + Math.sin(i * 0.9) * 5, i * 40]
for (let i = 0; i < 9; i++) g.spawn("torus", { at: path(i), params: { size: [8, 0.6, 8], thickness: 0.3 }, rot: [90, 0, 0], color: "gold", glow: 0.6, tag: ["ring", "trigger"] })
g.spawn("torus", { at: path(9), params: { size: [11, 0.8, 11], thickness: 0.45 }, rot: [90, 0, 0], color: "lime", glow: 0.6, tag: "goal" })
const passed = new Set()
g.onTouch("player", "ring", (p, ring) => {
  if (passed.has(ring.id)) return
  passed.add(ring.id)
  g.score += 1
  ring.color = "mint"
  ring.emissive = 0.3
  g.sfx("gem", { pitch: 1 + passed.size * 0.08 })
  g.fx("sparkle", ring.pos)
})
g.countdown(50, () => g.lose("Out of time"))
