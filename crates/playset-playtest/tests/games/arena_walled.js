g.title("Walled arena")
g.goal("Defeat the slimes")
g.world({ sky: "sunset", ground: "sand" })
const p = g.spawn("capsule", { at: [0, 1, 0], color: "teal", control: "twinstick", tag: "player" })
g.camera.topdown(p)
for (const x of [-12, 12]) g.spawn("box", { at: [x, 1, 0], scale: [1, 2, 24], color: "stone" })
for (const z of [-12, 12]) g.spawn("box", { at: [0, 1, z], scale: [24, 2, 1], color: "stone" })
for (const [x, z] of [[20, 20], [-20, 20], [20, -20]]) {
  g.spawn("box", { at: [x, 1, z], scale: [6, 2, 6], color: "slate" })
  g.spawn("sphere", { at: [x, 3, z], tag: "enemy", ai: "chase", health: 3 })
}
g.onDeath("enemy", () => { if (g.count("enemy") === 0) g.win("Arena cleared") })
