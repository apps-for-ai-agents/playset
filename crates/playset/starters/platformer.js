g.title("Sky Steps", { goal: "Grab every gem, then touch the green beacon" })
g.world({ sky: "day", ground: "grass" })
const gap = g.tune("gap", 2.5, { min: 1, max: 4.5 })
const rise = g.tune("rise", 0.8, { min: 0.2, max: 2 })
const player = g.spawn("capsule", { at: [0, 1, 0], color: "crimson", control: "platformer", tag: "player" })
g.camera.follow(player, { distance: 10, height: 5 })
let z = 7, y = 0.5
for (let i = 0; i < 5; i++) {
  g.spawn("box", { at: [0, y, z], scale: [4, 1, 4], color: i % 2 ? "stone" : "slate" })
  if (i < 4) g.spawn("sphere", { at: [0, y + 1.3, z], scale: 0.6, color: "gold", tag: "pickup", spin: 90, bob: 0.2 })
  if (i < 4) { z += 4 + gap; y += rise }
}
g.spawn("cylinder", { at: [0, y + 1.5, z], scale: [0.7, 2, 0.7], color: "lime", glow: 1, tag: "goal" })
g.spawn("sphere", { at: [6, 0.6, 16], scale: 1.1, color: "purple", tag: "enemy", ai: { type: "patrol", points: [[6, 0.6, 12], [-6, 0.6, 12]], speed: 3 } })
