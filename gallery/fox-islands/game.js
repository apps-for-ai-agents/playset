// Fox Sky Hop: a little fox hops across floating sky islands collecting gems, then reaches the flag.
g.title("Fox Sky Hop", { goal: "Collect every gem across the sky islands, then reach the flag" })
g.world({ sky: "golden", ground: false, fog: 0.3, bloom: 0.4 })

const gap = g.tune("gap", 0.8, { min: 0.6, max: 1.4 })   // scales distances between islands

const fox = g.spawn("fox", { at: [0, 0, 0], control: { type: "platformer", jump: 2.4 }, tag: "player" })

// Island path: [x, y, z, radius]
const islands = [
  [0, 0, 0, 4.5],
  [0, 0.5, 10, 3],
  [5, 1.2, 18, 3],
  [12, 2.0, 23, 3.2],
  [12, 2.6, 33, 4],      // checkpoint island
  [4, 3.2, 38, 2.6],
  [-4, 4.0, 42, 2.6],
  [-9, 4.6, 49, 3],
  [-5, 5.2, 57, 2.6],
  [0, 5.8, 66, 4.5],     // flag island
]
const gemColors = ["sky", "purple", "lime", "gold", "orange"]

islands.forEach(([x, y, z, r], i) => {
  const p = [x * gap, y, z * gap]
  g.spawn("floating_island", { at: p, params: { radius: r, depth: r * 1.4, seed: i + 3 } })
  if (i > 0 && i < islands.length - 1 && i !== 4) {
    g.spawn("gem", { at: [p[0], p[1] + 0.8, p[2]], tag: "pickup", spin: 120, bob: 0.2,
      color: gemColors[i % gemColors.length] })
  }
})

// Bonus gem on the checkpoint island
g.spawn("gem", { at: [12 * gap - 1.5, 3.4, 33 * gap - 2], tag: "pickup", spin: 120, bob: 0.2, color: "cyan" })

// A drifting wooden ferry carries the fox out to a tiny side island with a big pink gem
g.spawn("floating_island", { at: [-16.5 * gap, 4.0, 42 * gap], params: { radius: 2, depth: 3, seed: 21 } })
const mover = g.spawn("platform", { at: [-8.6 * gap, 3.4, 42 * gap], size: [2.4, 0.6, 2.4], params: { style: "wood" }, body: "kinematic" })
g.tween(mover, { x: -13 * gap }, { time: 2.2, ease: "sineInOut", loop: "yoyo" })
g.spawn("gem", { at: [-16.5 * gap, 4.8, 42 * gap], tag: "pickup", spin: 120, bob: 0.2, color: "pink", value: 3 })

const cp = islands[4]
g.spawn("checkpoint", { at: [cp[0] * gap + 2, cp[1], cp[2] * gap], tag: "checkpoint" })

const last = islands[islands.length - 1]
g.spawn("flag", { at: [last[0] * gap, last[1], last[2] * gap + 1.5], tag: "goal" })

// Decor on the islands
g.spawn("tree", { at: [-2.5, 0, -2], scale: 0.9 })
g.spawn("flowers", { at: [2, 0, -1.5] })
g.spawn("bush", { at: [cp[0] * gap - 2.2, cp[1], cp[2] * gap + 1.5] })
g.spawn("pine", { at: [last[0] * gap - 2.8, last[1], last[2] * gap - 1], scale: 0.9 })
g.spawn("rock", { at: [last[0] * gap + 2.6, last[1], last[2] * gap - 1.5] })
for (let i = 0; i < 10; i++) {
  g.spawn("cloud", { at: [g.rand(-40, 40), g.rand(-8, 14), g.rand(-10, 80)], scale: g.rand(2, 4), body: "none" })
}

g.rules({ collectAll: true })
g.hud({ score: true, scoreLabel: "Gems" })
g.lives = 5

fox.onJump(() => g.sfx("jump"))
fox.onLand(() => g.fx("dust", fox.pos))
g.after(0.3, () => g.banner("Hop to the flag!", 2))

g.bot({ order: ["pickup", "goal"] })
g.metric("height", () => fox.y)
g.music("upbeat")
