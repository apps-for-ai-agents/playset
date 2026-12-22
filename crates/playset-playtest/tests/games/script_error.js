g.title("Broken")
g.world({ sky: "day", ground: "grass" })
const p = g.spawn("capsule", { at: [0, 1, 0], control: "platformer", tag: "player" })
g.camera.follow(p)
let boss = null
g.after(1.5, () => {
  boss.pos = [0, 1, 5]
})
g.spawn("box", { at: [0, 0.5, 12], color: "lime", tag: "goal" })
