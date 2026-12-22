g.title("Marble Canyon", { goal: "Roll past the spinner to the golden pad" })
g.world({ ground: false })
g.music("lofi")

const ball = g.spawn("marble", { at: [0, 5.5, 0], control: "marble", tag: "player" })

g.spawn("block", { at: [0, 4, 0], size: [6, 1, 6] })
g.spawn("block", { at: [0, 5, -3.25], size: [7, 0.6, 0.5] })
for (const x of [-3.25, 3.25]) g.spawn("block", { at: [x, 5, 0], size: [0.5, 0.6, 6] })
g.spawn("ramp", { at: [0, 1, 8], size: [6, 4, 10], rot: 180 })
g.spawn("block", { at: [0, 0, 19], size: [10, 1, 12] })
g.spawn("block", { at: [0, 1, 25.25], size: [10, 1, 0.5] })
g.spawn("block", { at: [-5.25, 1, 19], size: [0.5, 1, 12] })
g.spawn("block", { at: [5.25, 1, 15.5], size: [0.5, 1, 5] })
g.spawn("block", { at: [0, 1, 19], size: [7, 0.5, 0.5], color: "crimson", body: "kinematic", spin: 70 })

g.spawn("block", { at: [11, 0, 21], size: [12, 1, 8] })
g.spawn("ramp", { at: [21, 1, 21], size: [8, 1.5, 8], rot: 90 })
g.spawn("block", { at: [29, 1.5, 21], size: [8, 1, 8] })
g.spawn("cylinder", { at: [29, 2.5, 21], scale: [2.5, 0.2, 2.5], color: "gold", glow: 1, tag: "goal" })
g.spawn("flag", { at: [30.5, 2.5, 23] })

for (let i = 0; i < 3; i++) g.spawn("gem", { at: [0, 1.2, 15 + i * 2], tag: "pickup" })
for (let i = 0; i < 4; i++) g.spawn("gem", { at: [7 + i * 2.5, 1.2, 21], tag: "pickup" })

g.countdown(60, () => g.lose("Out of time"))
