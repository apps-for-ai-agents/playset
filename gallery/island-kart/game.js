g.title("Palm Cove Grand Prix", { goal: "Finish first in the three-lap race around the island" })
g.world({ terrain: "island", sky: "day", waterColor: "#1fb5c9", bloom: 0.4, saturation: 1.15 })
g.track({ shape: "bean", size: 80, width: 11, decor: 2 })
const colors = ["orange", "gold", "mediumorchid", "deepskyblue", "limegreen"]
const race = g.race({ laps: 3, rivals: 5, boosts: 5, music: "racing", skill: [0.62, 0.8],
  color: "crimson", colors })
race.rivals.forEach((k, i) => { k.color = colors[i] })
g.scatter({ palm: 8, bush: 2, flowers: 2, rock: 1, rock_flat: 1 }, { count: 400, seed: 7 })
g.spawn("hut", { at: [0, 0, 0], rot: 30 })
g.spawn("hut", { at: [8, 0, 6], rot: -40 })
