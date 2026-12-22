g.title("Restart")
g.world({ sky: "day", ground: "grass" })
const hero = g.spawn("capsule", { at: [0, 1, 0], color: "crimson", control: "platformer", tag: "player" })
let steps = 0
g.onUpdate(() => {
  steps++
  if (steps === 60) g.win()
})
