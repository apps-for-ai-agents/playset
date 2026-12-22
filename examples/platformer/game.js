g.title("Sky Meadow", { goal: "Grab the coins and reach the flag" })
g.world({ sky: "day", ground: "grass" })
g.music("adventure")

const hero = g.spawn("hero", { at: [0, 0, 0], control: "platformer", tag: "player" })
g.camera.follow(hero)

const steps = [
  [0, 1, 7], [3, 2, 11], [0, 3.2, 15], [-3, 4.4, 19], [0, 5.6, 23.5],
]
for (const [x, y, z] of steps) {
  g.spawn("platform", { at: [x, y, z], scale: [2.2, 1, 2.2] })
  g.spawn("coin", { at: [x, y + 1.4, z], tag: "pickup" })
}

const lift = g.spawn("platform", { at: [4, 5.6, 27], scale: [2.4, 1, 2.4], color: "orange" })
lift.tween({ x: -4 }, { time: 2.2, loop: "yoyo", ease: "sineInOut" })

g.spawn("platform", { at: [0, 6.4, 32], scale: [3.5, 1, 3.5] })
g.spawn("checkpoint", { at: [0, 6.4, 32], tag: "checkpoint" })

for (let i = 0; i < 3; i++) {
  const s = g.spawn("slime", { at: [-6 + i * 6, 0, 14 + i * 4], ai: { type: "patrol", points: [[-6 + i * 6, 0, 12 + i * 4], [-6 + i * 6, 0, 18 + i * 4]], speed: 2 }, tag: "enemy" })
}

g.spawn("platform", { at: [0, 7.6, 38], scale: [3, 1, 3] })
g.spawn("spikes", { at: [0, 7.6, 38.6], tag: "hazard", scale: 0.8 })
g.spawn("platform", { at: [0, 8.8, 44], scale: [4, 1, 4] })
g.spawn("flag", { at: [0, 8.8, 45], tag: "goal" })

g.scatter(["tree", "pine", "bush", "rock", "flowers", "grass"], { count: 140, area: [-40, -20, 40, 70], seed: 3 })
