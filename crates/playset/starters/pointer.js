g.title("Pop Ten", { goal: "Click ten balloons before time runs out" })
g.world({ sky: "day", ground: "grass" })
g.camera.fixed([0, 6, 16], [0, 3, 0])
let popped = 0
function balloon() {
  g.spawn("sphere", { at: [g.rand(-7, 7), g.rand(1.5, 6), g.rand(-3, 2)], scale: 1.2, color: g.pick(["red", "gold", "royalblue", "violet"]), tag: "target", bob: 0.3 })
}
for (let i = 0; i < 4; i++) balloon()
g.onClick(e => {
  if (!e || !e.has("target")) return
  e.destroy()
  popped++
  g.score = popped
  if (popped >= 10) g.win("All popped")
  else balloon()
})
g.countdown(40, () => g.lose("Out of time"))
