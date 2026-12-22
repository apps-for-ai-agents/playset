g.title("Sky Meadow", { goal: "Climb the floating isles, grab the coins and reach the flag" })
g.world({ ground: false })
g.music("upbeat")

const hero = g.spawn("hero", { at: [0, 0, 0], control: "platformer", tag: "player" })
g.spawn("platform", { at: [0, -1, 0.5], size: [9, 1, 9] })

g.spawn("slime", { at: [-3.5, 0, 3.5], ai: { type: "patrol", points: [[-3.5, 0, 3.5], [3.5, 0, 3.5]], speed: 1.5 }, tag: "enemy" })

const isles = [[0, 0, 6.5], [2.5, 1, 10.5], [0, 2, 14.5], [-2.5, 3, 18.5], [0, 4, 22.5]]
for (const [x, y, z] of isles) {
  g.spawn("platform", { at: [x, y, z], size: [3.5, 1, 3.5] })
  g.spawn("coin", { at: [x, y + 2, z], tag: "pickup", spin: 90 })
}

g.spawn("platform", { at: [0, 4, 28], size: [9, 1, 5] })
g.spawn("checkpoint", { at: [0, 5, 28], params: { width: 6 }, scale: 1.35, tag: "checkpoint" })

g.spawn("platform", { at: [0, 5, 34], size: [4, 1, 6] })
g.spawn("spikes", { at: [-1.1, 6, 34], tag: "hazard", scale: 0.8 })
g.spawn("coin", { at: [1, 7.4, 34], tag: "pickup", spin: 90 })

g.spawn("platform", { at: [0, 6, 40.5], size: [5, 1, 5] })
g.spawn("flag", { at: [0, 7, 41.5], tag: "goal" })
