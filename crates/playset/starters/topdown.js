g.title("Lantern Garden", { goal: "Light all four lanterns" })
g.world({ ground: "grass" })
const player = g.spawn("hero", { at: [0, 0, 0], control: "topdown", tag: "player" })
g.spawn("well", { at: [0, 0, 5] })
for (const x of [-3, 3]) g.spawn("bench", { at: [x, 0, 5], rot: x < 0 ? 90 : -90 })
const spots = [[10, 10], [-10, 10], [10, -10], [-10, -10]]
for (const [x, z] of spots) {
  g.spawn("block", { at: [x * 0.5, 0.75, z], scale: [6, 1.5, 1] })
  g.spawn("lamp", { at: [x, 0, z], tag: "interact", body: "sensor" })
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
