g.title("Bone Room", { goal: "Defeat every skeleton" })
g.world({ ground: "stone" })
const hero = g.spawn("knight", { at: [0, 0, 0], control: "topdown", tag: "player", weapon: "sword" })
for (const [x, z] of [[-7, -6], [7, -6], [-7, 6], [7, 6], [0, -8], [0, 8]]) g.spawn("block", { at: [x * 1.6, 0, z * 1.6], scale: [1, 2, 1] })
for (const [x, z] of [[5, 6], [-6, 4], [6, -5], [-4, -7], [0, 10]]) g.spawn("skeleton", { at: [x, 0, z], tag: "enemy", health: 2, ai: { type: "chase", speed: 2.5 } })
g.onDeath("enemy", () => {
  if (g.count("enemy") === 0) g.win("The room is clear")
})
