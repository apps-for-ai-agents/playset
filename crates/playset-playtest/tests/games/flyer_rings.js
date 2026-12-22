g.title("Ring Run", { goal: "Fly through every ring, then the gate" })
g.world({ sky: "day", ground: "grass" })

const p = g.spawn("plane_vehicle", { at: [0, 12, 0], control: "flyer", tag: "player" })
g.camera.chase(p)

const spots = [[-18, 9, 30], [-20, 16, 60], [18, 7, 90], [14, 20, 125], [-6, 8, 160]]
let got = 0
for (const at of spots) {
  g.spawn("torus", { at, color: "gold", scale: 5, rot: [90, 0, 0] })
  const hole = g.spawn("sphere", { at, scale: 5.5, tag: "ring" })
  hole.visible = false
}
g.spawn("block", { at: [0, 0, 75], scale: [12, 40, 4], color: "gray", tag: "pillar" })
g.spawn("block", { at: [0, 0, 108], scale: [90, 15, 3], color: "brown", tag: "pillar" })
const gate = g.spawn("block", { at: [0, 12, 195], scale: [30, 30, 2], tag: "goal" })
gate.visible = false
g.spawn("flag", { at: [40, 0, 120], scale: 3 })

p.onTouch("ring", (h) => {
  if (!h.alive) return
  got++
  g.score = got
  h.destroy()
})
p.onTouch("pillar", () => {
  if (g.state === "playing") g.lose("Hit a pillar")
})
p.onTouch("goal", () => {
  if (g.state === "playing") g.win(`${got}/${spots.length} rings`)
})
g.onUpdate(() => {
  if (g.state === "playing" && p.y < 1.2) g.lose("Crashed")
})
