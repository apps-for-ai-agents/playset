g.title("Oval Rush", { goal: "Win the 3-lap race" })
g.world({ sky: "day", ground: "grass" })
g.music("racing")

const t = g.track({ shape: "oval", size: 70, width: 12 })
g.laps(3)

const you = g.spawn("kart", { at: t.grid[0], rot: t.yaw, control: "kart", tag: "player", color: "red" })
const colors = ["dodgerblue", "gold", "limegreen"]
for (let i = 0; i < 3; i++) {
  g.spawn("kart", { at: t.grid[i + 1], rot: t.yaw, control: "kart", ai: { type: "racer", skill: 0.75 + i * 0.08 }, color: colors[i], tag: "rival" })
}
g.camera.chase(you)

g.scatter(["tree", "pine", "rock", "bush", "tyres"], { count: 120, area: [-110, -80, 110, 80], seed: 7 })
g.onLap((lap) => g.banner(lap < 3 ? "Lap " + (lap + 1) : "Final lap!"))
