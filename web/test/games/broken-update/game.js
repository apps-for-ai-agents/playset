g.title("Broken in update")
g.world({ sky: "overcast" })
g.spawn("box", { at: [0, 0.5, 0], color: "teal", body: "static" })
let n = 0
g.onUpdate(dt => {
  n += 1
  if (n > 30) {
    const player = null
    player.jump()
  }
})
