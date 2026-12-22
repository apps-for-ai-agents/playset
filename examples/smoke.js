g.title("Smoke")
g.goal("Collect the coins")
g.world({ sky: "day", ground: "grass" })
const p = g.spawn("capsule", { at: [0, 1, 0], color: "crimson", control: "platformer", tag: "player" })
for (let i = 0; i < 5; i++) g.spawn("sphere", { at: [0, 1, 3 + i * 2], scale: 0.6, color: "gold", tag: "pickup", spin: 90 })
g.spawn("box", { at: [0, 0.5, 16], tag: "goal", color: "lime" })
let ticks = 0
g.onUpdate(dt => { ticks++ })
g.every(1, () => g.log("tick", ticks, p.pos.z.toFixed(2), g.score))
