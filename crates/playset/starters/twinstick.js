g.title("Slime Arena", { goal: "Clear all the slimes" })
g.world({ ground: "sand" })
const enemySpeed = g.tune("enemy_speed", 3.2, { min: 1, max: 7 })
const player = g.spawn("robot", { at: [0, 0, 0], control: "twinstick", tag: "player", health: 5 })
for (const x of [-15, 15]) g.spawn("block", { at: [x, 0, 0], scale: [1, 2, 31] })
for (const z of [-15, 15]) g.spawn("block", { at: [0, 0, z], scale: [31, 2, 1] })
for (const [x, z] of [[-6, 6], [6, -6], [7, 7], [-7, -5]]) g.spawn("crate", { at: [x, 0, z] })
for (const [x, z] of [[-13, 13], [13, 13], [-13, -13], [13, -13]]) g.spawn("torch", { at: [x, 0, z] })
let cooldown = 0
g.onUpdate(dt => {
  cooldown -= dt
  if (g.input.fire && cooldown <= 0) { player.shoot(); cooldown = 0.18 }
})
let wave = 0
function spawnWave() {
  wave++
  for (let i = 0; i < 2 + wave * 2; i++) {
    const a = (i / (2 + wave * 2)) * Math.PI * 2
    g.spawn("slime", { at: [Math.cos(a) * 9, 0, Math.sin(a) * 9], size: 1.5, tag: "enemy", ai: { type: "chase", speed: enemySpeed }, health: 2 })
  }
  g.banner("Wave " + wave)
}
spawnWave()
g.onDeath("enemy", () => {
  if (g.count("enemy") > 0) return
  if (wave < 3) g.after(1, spawnWave)
  else g.win("Arena cleared")
})
