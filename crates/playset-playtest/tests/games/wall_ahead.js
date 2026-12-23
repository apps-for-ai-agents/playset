g.title("Pillar Ahead", { goal: "Fly to the beacon" })
g.world({ sky: "day", ground: false, clouds: false, decor: false, killY: -200 })
const plane = g.spawn("plane_vehicle", { at: [0, 20, 0], control: "flyer", tag: "player" })
let fuel = 12
g.onUpdate((dt) => {
  if (g.state !== "playing") return
  fuel -= dt
  if (Math.abs(plane.x) < 8 && plane.z > 25 && plane.z < 40) fuel -= 8 * dt
  if (fuel <= 0) g.lose("Out of fuel")
})
g.spawn("block", { at: [0, 0, 32], size: [16, 60, 15], color: "gray", body: "none" })
g.spawn("sphere", { at: [40, 20, 80], size: 8, color: "lime", tag: "goal" })
