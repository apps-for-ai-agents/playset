g.title("Fast Rivals", { goal: "Win the 2-lap race" })
g.world({ sky: "day" })
const t = g.track({ size: 40 })
for (let i = 1; i <= 3; i++) {
  g.spawn("kart", { at: t.grid[i], rot: t.yaw, control: { type: "kart", topSpeed: 60 }, ai: "racer", tag: "rival" })
}
g.race({ laps: 2, rivals: 0 })
