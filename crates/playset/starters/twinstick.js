g.title("Slime Arena", { goal: "Clear all the slimes" })
g.world({ sky: "sunset", ground: "sand" })
const enemySpeed = g.tune("enemy_speed", 3.2, { min: 1, max: 7 })
const player = g.spawn("capsule", { at: [0, 1, 0], color: "teal", control: "twinstick", tag: "player", health: 5 })
g.camera.topdown(player)
for (const x of [-15, 15]) g.spawn("box", { at: [x, 1, 0], scale: [1, 2, 31], color: "stone" })
for (const z of [-15, 15]) g.spawn("box", { at: [0, 1, z], scale: [31, 2, 1], color: "stone" })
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
    g.spawn("sphere", { at: [Math.cos(a) * 12, 0.8, Math.sin(a) * 12], scale: 1.2, color: "lime", tag: "enemy", ai: { type: "chase", speed: enemySpeed }, health: 2 })
  }
  g.banner("Wave " + wave)
}
spawnWave()
g.onDeath("enemy", () => {
  if (g.count("enemy") > 0) return
  if (wave < 3) g.after(1, spawnWave)
  else g.win("Arena cleared")
})
