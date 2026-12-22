g.title("Sky Steps", { goal: "Grab every gem, then touch the green beacon" })
g.world({ ground: false })
const gap = g.tune("gap", 2.5, { min: 1, max: 4.5 })
const rise = g.tune("rise", 0.8, { min: 0.2, max: 2 })
const player = g.spawn("hero", { at: [0, 0, 0], control: "platformer", tag: "player" })
g.spawn("block", { at: [0, -1, 0], scale: [7, 1, 7] })
g.spawn("tree", { at: [2.6, 0, 1.8] })
g.spawn("bush", { at: [-2.6, 0, 2.2] })
let z = 7, y = 0.5
for (let i = 0; i < 5; i++) {
  g.spawn("block", { at: [0, y - 0.5, z], scale: [i === 2 ? 7 : 4, 1, 4] })
  if (i < 4) g.spawn("gem", { at: [0, y + 1.3, z], tag: "pickup", spin: 90, bob: 0.2 })
  if (i < 4) { z += 4 + gap; y += rise }
}
g.spawn("cylinder", { at: [0, y + 0.5, z], scale: [0.7, 2, 0.7], color: "lime", glow: 1, tag: "goal" })
const y2 = 0.5 + rise * 2 + 0.5, z2 = 7 + (4 + gap) * 2
g.spawn("slime", { at: [3, y2, z2], tag: "enemy", ai: { type: "patrol", points: [[3, y2, z2], [-3, y2, z2]], speed: 2 } })
