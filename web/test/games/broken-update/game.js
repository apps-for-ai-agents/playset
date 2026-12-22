g.title("Broken in update")
g.color("teal")
let n = 0
g.onUpdate(dt => {
  n += 1
  if (n > 30) {
    const player = null
    player.jump()
  }
})
