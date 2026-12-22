g.title("Spinning Triangle")
g.color("gold")
g.controls({ move: "slide", jump: "spin faster" })
let t = 0
g.onUpdate(dt => {
  t += dt
  g.color(Math.floor(t / 3) % 2 ? "mint" : "gold")
})
