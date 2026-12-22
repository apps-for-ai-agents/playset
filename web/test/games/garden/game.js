g.title("Marble Garden")
g.world({ sky: "sunset", fog: 0.5 })
const ball = g.spawn("sphere", { at: [0, 2, 0], radius: 0.6, color: "crimson", control: "marble", tag: "player" })
g.camera.follow(ball, { distance: 9, height: 4.5 })
const colors = ["gold", "mint", "sky", "rose", "violet", "orange"]
for (let i = 0; i < 18; i++) {
  const a = (i / 18) * Math.PI * 2
  const r = 7 + (i % 3) * 2.5
  g.spawn("box", { at: [Math.cos(a) * r, 0.6 + (i % 4) * 0.4, Math.sin(a) * r], size: [1.2, 1.2 + (i % 4) * 0.8, 1.2], color: colors[i % colors.length], body: "static" })
}
for (let i = 0; i < 8; i++) {
  const a = (i / 8) * Math.PI * 2 + 0.2
  g.spawn("cylinder", { at: [Math.cos(a) * 3.5, 0.4, Math.sin(a) * 3.5], radius: 0.35, height: 0.8, color: "cream", body: "static" })
}
g.spawn("ramp", { at: [0, 0.5, -6], size: [3, 1, 4], color: "stone", body: "static" })
g.light([0, 2.5, 0], { color: "amber", intensity: 4, range: 9 })
