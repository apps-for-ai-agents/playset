g.title("Far Arena", { goal: "Clear the arena of slimes" })
g.world({ ground: "sand" })
const hero = g.spawn("robot", { at: [0, 0, 0], control: "twinstick", tag: "player", health: 5 })
g.camera.topdown(hero, { height: 26 })
for (const x of [-15, 15]) g.spawn("block", { at: [x, 1, 0], scale: [1, 2, 31] })
for (const z of [-15, 15]) g.spawn("block", { at: [0, 1, z], scale: [31, 2, 1] })
for (let i = 0; i < 6; i++) {
  const a = (i / 6) * Math.PI * 2
  g.spawn("slime", { at: [Math.cos(a) * 9, 0, Math.sin(a) * 9], size: 1.5, tag: "enemy", health: 2, ai: { type: "chase", speed: 3.2 } })
}
let cooldown = 0
g.onUpdate(dt => {
  cooldown -= dt
  if (g.input.fire && cooldown <= 0) { hero.shoot(); cooldown = 0.18 }
})
g.onDeath("enemy", () => { if (g.count("enemy") === 0) g.win("Arena cleared") })
