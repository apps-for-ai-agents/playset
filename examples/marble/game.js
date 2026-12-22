g.title("Marble Run", { goal: "Roll to the goal before time runs out" })
g.world({ sky: "sunset", ground: false, killY: -15 })
g.music("chill")

const ball = g.spawn("marble", { at: [0, 2, 0], control: "marble", tag: "player", color: "deepskyblue" })
g.camera.follow(ball, { distance: 9, height: 4 })

g.spawn("block", { at: [0, 0, 6], size: [6, 1, 16], color: "lightsteelblue" })
g.spawn("ramp", { at: [0, 0.5, 16], size: [6, 2, 6], rot: 0, color: "slategray" })
g.spawn("block", { at: [0, 1.5, 24], size: [4, 1, 10], color: "lightsteelblue" })
const spinner = g.spawn("block", { at: [0, 2.6, 24], size: [7, 0.6, 0.6], color: "crimson", body: "kinematic", spin: 90 })
g.spawn("block", { at: [5, 1.5, 32], size: [14, 1, 4], color: "lightsteelblue" })
g.spawn("block", { at: [11, 1.5, 40], size: [4, 1, 14], color: "lightsteelblue" })
g.spawn("block", { at: [11, 1.5, 52], size: [8, 1, 8], color: "khaki" })
g.spawn("flag", { at: [11, 2, 54], tag: "goal" })

for (let i = 0; i < 6; i++) g.spawn("gem", { at: [0, 1.4, 2 + i * 3], tag: "pickup" })
for (let i = 0; i < 4; i++) g.spawn("gem", { at: [i * 3, 2.8, 32], tag: "pickup" })

g.countdown(60, () => g.lose("Out of time"))
