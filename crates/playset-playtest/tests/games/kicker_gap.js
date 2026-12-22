g.title("Kicker Gap", { goal: "Roll up the kicker, jump the gap and reach the gold pad" })
g.world({ sky: "day", ground: false })
function slab(a, b, color) {
  const dy = b[1] - a[1], dz = b[2] - a[2]
  const len = Math.hypot(dy, dz)
  const pitch = Math.atan2(-dy, dz) * 180 / Math.PI
  const c = Math.cos(pitch * Math.PI / 180)
  g.spawn("block", { at: [0, (a[1] + b[1]) / 2 - 0.25 / c, (a[2] + b[2]) / 2], scale: [6, 0.5, len], rot: [pitch, 0, 0], color })
}
g.spawn("block", { at: [0, 5.75, 0], scale: [6, 0.5, 6], color: "cream" })
slab([0, 6, 3], [0, 1, 23], "white")
slab([0, 1, 23], [0, 2.4, 29], "orange")
g.spawn("block", { at: [0, 2.15, 41], scale: [10, 0.5, 14], color: "cream" })
const ball = g.spawn("marble", { at: [0, 7, 0], control: "marble", tag: "player" })
g.camera.follow(ball, { distance: 9, height: 4 })
g.spawn("cylinder", { at: [0, 2.5, 44], scale: [3, 0.2, 3], color: "gold", tag: "goal" })
