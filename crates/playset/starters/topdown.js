g.title("Lantern Garden", { goal: "Light all four lanterns" })
g.world({ sky: "dawn", ground: "grass" })
const player = g.spawn("capsule", { at: [0, 1, 0], color: "orange", control: "topdown", tag: "player" })
g.camera.follow(player, { distance: 14, height: 11 })
const spots = [[10, 10], [-10, 10], [10, -10], [-10, -10]]
for (const [x, z] of spots) {
  g.spawn("box", { at: [x * 0.5, 0.75, z], scale: [6, 1.5, 1], color: "stone" })
  g.spawn("cylinder", { at: [x, 0.75, z], scale: [0.6, 1.5, 0.6], color: "slate", tag: "interact", body: "sensor" })
}
let lit = 0
g.onTouch("player", "interact", (p, lamp) => {
  if (lamp.has("lit")) return
  lamp.tag("lit")
  lamp.flash("gold", 0.5)
  g.light(lamp.pos, { color: "gold", range: 6 })
  g.score += 1
  lit++
  if (lit === spots.length) g.win("The garden glows")
})
