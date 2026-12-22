g.title("Rail Bend", { goal: "Roll to the flag" })
g.world({ sky: "golden", ground: false })
function seg(a, b, rails) {
  const dx = b[0] - a[0], dy = b[1] - a[1], dz = b[2] - a[2]
  const flat = Math.hypot(dx, dz), len = Math.hypot(flat, dy)
  const yaw = Math.atan2(dx, dz) * 180 / Math.PI, pitch = Math.atan2(-dy, flat) * 180 / Math.PI
  const mid = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2]
  g.spawn("block", { at: [mid[0], mid[1] - 0.25 / Math.cos(pitch * Math.PI / 180), mid[2]], scale: [5, 0.5, len], rot: [pitch, yaw, 0] })
  if (rails) for (const s of [-1, 1]) {
    const r = yaw * Math.PI / 180
    g.spawn("block", { at: [mid[0] + Math.cos(r) * s * 2.5, mid[1] + 0.5, mid[2] - Math.sin(r) * s * 2.5], scale: [0.3, 1, len], rot: [pitch, yaw, 0], color: "sky" })
  }
}
const P = [[26, 26, 62], [14, 26, 62], [6, 23, 70], [6, 18, 84], [6, 17.4, 90]]
for (let i = 0; i < P.length - 1; i++) seg(P[i], P[i + 1], i === 0 || i === 2)
for (let i = 1; i < P.length - 1; i++) g.spawn("cylinder", { at: [P[i][0], P[i][1] - 0.26, P[i][2]], scale: [5, 0.5, 5] })
g.spawn("block", { at: [30, 25.75, 62], scale: [8, 0.5, 7] })
g.spawn("block", { at: [6, 17.15, 94], scale: [7, 0.5, 8] })
g.spawn("checkpoint", { at: P[2], tag: "checkpoint" })
const ball = g.spawn("marble", { at: [31, 27, 62], control: "marble", tag: "player" })
g.camera.follow(ball, { distance: 9, height: 4.5 })
g.spawn("flag", { at: [6, 17.4, 96], tag: "goal" })
ball.onTouch("goal", () => g.win("Down"))
g.onUpdate(() => { if (ball.y < 5) g.lose("Fell") })
