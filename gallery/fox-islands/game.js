// Fox Islands: a little fox hops across floating sky islands, gathering gems on the way to the flag.
g.title("Fox Islands", { goal: "Collect every gem across the sky islands, then reach the flag" })
g.world({ sky: "golden", ground: false, fog: 0.3, bloom: 0.6 })

const gap = g.tune("gap", 1.1, { min: 1.5, max: 4.5 })        // edge-to-edge distance between islands
const jump = g.tune("jump", 2.4, { min: 1.6, max: 3.5 })

// Island path: [x, y, z, radius]
const R = 3.6
const step = R * 2 + gap
const path = [
  [0, 0, 0, 4.5],
  [0, 0.5, step + 0.9, R],
  [3, 1.2, step * 2 + 1.3, R],
  [7, 1.8, step * 3 + 1.3, R],
  [7, 2.4, step * 4 + 1.3, 4],            // checkpoint island
  [2, 3.0, step * 5 + 2.1, R],
  [-3, 3.6, step * 6 + 2.1, R],
  [-3, 4.2, step * 7 + 2.1, R],
  [0, 4.8, step * 8 + 2.9, 4.5],          // flag island
]

path.forEach(([x, y, z, r], i) => {
  g.spawn("floating_island", { at: [x, y, z], params: { radius: r, depth: r * 1.4, seed: i + 3 } })
})

// The fox
g.spawn("fox", { at: [0, 0, 0], control: { type: "platformer", jump }, tag: "player" })

// Gems: a pair on each middle island, colours rotate
const colors = ["deepskyblue", "violet", "limegreen", "gold", "tomato"]
for (let i = 1; i < path.length - 1; i++) {
  const [x, y, z] = path[i]
  g.spawn("gem", { at: [x - 1, y + 0.6, z], tag: "pickup", color: colors[i % colors.length], spin: 120, bob: 0.15 })
  g.spawn("gem", { at: [x + 1, y + 0.6, z], tag: "pickup", color: colors[(i + 2) % colors.length], spin: 120, bob: 0.15 })
}

// Checkpoint midway
g.spawn("checkpoint", { at: [path[4][0] + 1.5, path[4][1], path[4][2] + 2.2] })

// Flag at the end
const last = path[path.length - 1]
g.spawn("flag", { at: [last[0], last[1], last[2] + 1], tag: "goal" })

// A little dressing on the islands
path.forEach(([x, y, z, r], i) => {
  if (i === 0 || i === path.length - 1) {
    g.spawn("tree", { at: [x - r + 1.4, y, z + r - 1.6], scale: 0.8 })
    g.spawn("flowers", { at: [x + r - 1.2, y, z - 0.8] })
  } else if (i % 2 === 0) {
    g.spawn("mushroom", { at: [x + 0.2, y, z - r + 1.0], scale: 0.7 })
  } else {
    g.spawn("flowers", { at: [x, y, z + r - 1.0] })
  }
})

// Drifting clouds for depth
for (let i = 0; i < 14; i++) {
  g.spawn("cloud", { at: [g.rand(-30, 30), g.rand(-8, 10), g.rand(-10, 90)], scale: g.rand(1.5, 3.5), body: "none" })
}

g.rules({ collectAll: true })
g.hud({ scoreLabel: "Gems" })
g.lives = 5

const fox = g.player
fox.onJump(() => g.sfx("jump"))
fox.onLand(() => g.fx("dust", fox.pos))
g.onUpdate(() => g.metric("height", fox.y))

g.music("upbeat")
