g.title("Locked Gate", { goal: "Take the key and leave through the gate" })
g.world({ sky: "cave", ground: "#222018", decor: false })

const MAP = [
  "#########",
  "####G####",
  "####D####",
  "#.......#",
  "#..P.P..#",
  "#.......#",
  "#.....###",
  "#..@....#",
  "#.....#K#",
  "#########",
]
let hasKey = false
let door = null
for (let r = 0; r < MAP.length; r++) {
  for (let c = 0; c < MAP[r].length; c++) {
    const ch = MAP[r][c]
    const p = [(4 - c) * 2, 0, (7 - r) * 2]
    if (ch === "#") g.spawn("block", { at: p, size: [2, 2.4, 2], color: "#6b645c", tag: "wall" })
    if (ch === "P") g.spawn("pillar", { at: p, size: 3.2 })
    if (ch === "D") door = g.spawn("door", { at: p, size: [2, 3, 0.5], tag: "door" })
    if (ch === "G") g.spawn("portal", { at: p, size: 2.5, tag: "goal" })
    if (ch === "K") g.spawn("key", { at: [p[0], 0.8, p[2]], tag: "key" })
  }
}

const knight = g.spawn("knight", { at: [(4 - 3) * 2, 0, 0], control: "topdown", tag: "player", weapon: "sword" })
g.camera.topdown(knight)

g.onTouch("player", "key", (p, key) => {
  hasKey = true
  key.destroy()
})
g.onTouch("player", "door", () => {
  if (!hasKey || !door) return
  const d = door
  door = null
  d.untag("door")
  d.tween({ y: -3.2 }, { time: 0.8, then: () => d.destroy() })
})
g.countdown(60, () => g.lose("Too slow"))
