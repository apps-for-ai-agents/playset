// Sky Marble: roll a glass marble down a twisting track high above the clouds.
g.title("Sky Marble", { goal: "Roll the glass marble along the sky track and reach the goal flag" })
g.world({ sky: "day", ground: false, bloom: 0.4, clouds: true, killY: 0 })

const TOP = 20
const W = 6 // track width
const H = W / 2
const barSpeed = g.tune("barSpeed", 45, { min: 20, max: 120 })
const barLen = g.tune("barLen", 4.4, { min: 3, max: 5.6 })

// A flat slab whose top surface is at height `top`, spanning x0..x1 and z0..z1.
function slab(x0, x1, z0, z1, top, color) {
  const opts = { at: [(x0 + x1) / 2, top - 1, (z0 + z1) / 2], size: [x1 - x0, 1, z1 - z0] }
  if (color) opts.color = color
  return g.spawn("block", opts)
}
// Low glass rail standing on a surface at height `top`.
function rail(x0, x1, z0, z1, top) {
  g.spawn("block", { at: [(x0 + x1) / 2, top, (z0 + z1) / 2], size: [Math.max(x1 - x0, 0.3), 0.7, Math.max(z1 - z0, 0.3)], color: "cyan", glass: true })
}
function coins(from, to, n, y0, y1 = y0) {
  for (let i = 0; i < n; i++) {
    const t = n === 1 ? 0.5 : i / (n - 1)
    g.spawn("gem", { at: [from[0] + (to[0] - from[0]) * t, y0 + (y1 - y0) * t + 0.7, from[1] + (to[1] - from[1]) * t], tag: "pickup", spin: 120, bob: 0.15 })
  }
}
function spinner(x, z, top, speed) {
  g.spawn("cylinder", { at: [x, top, z], size: [0.5, 1, 0.5], color: "slate", body: "none" })
  return g.spawn("block", { at: [x, top + 0.15, z], size: [barLen, 0.6, 0.5], color: "crimson", emissive: 0.4, body: "kinematic", spin: speed })
}

// ---- Section 1: start pad, then a ramp down (heading +Z)
slab(-H, H, -4, 12, TOP)
rail(-H - 0.15, -H + 0.15, -4, 12, TOP)
rail(H - 0.15, H + 0.15, -4, 12, TOP)
rail(-H, H, -4.3, -3.9, TOP) // back wall
g.spawn("ramp", { at: [0, TOP - 4, 18], size: [W, 4, 12], rot: 180, color: "slate" })
coins([0, 4], [0, 10], 2, TOP)
coins([0, 14], [0, 22], 3, TOP - 0.7, TOP - 3.3)

// ---- Section 2: flat run with a spinning bar (top 16)
const T2 = TOP - 4
slab(-H, H, 24, 44, T2)
rail(-H - 0.15, -H + 0.15, 24, 50, T2)
rail(H - 0.15, H + 0.15, 24, 44, T2)
spinner(0, 34, T2, barSpeed)
coins([0, 28], [0, 40], 3, T2)

// ---- Turn right onto +X: corner pad and a bridge with two bars
slab(-H, H + 4, 44, 44 + W, T2)
slab(H + 4, 26, 44, 44 + W, T2, "#f2d7a0")
rail(-H, 26, 44 + W - 0.15, 44 + W + 0.15, T2) // outside of the bend
rail(H, 26, 43.85, 44.15, T2) // inside
g.spawn("checkpoint", { at: [0, T2, 47], tag: "checkpoint" })
spinner(12, 44 + H, T2, -barSpeed)
spinner(20, 44 + H, T2, barSpeed * 1.2)
coins([9, 44 + H], [24, 44 + H], 4, T2)

// ---- Jump ramp, gap, lower landing
g.spawn("ramp", { at: [29, T2, 44 + H], size: [W, 1.2, 6], rot: 90, color: "orange" })
// gap x 32..35
const T3 = T2 - 2
slab(35, 50, 40, 53, T3)
rail(49.7, 50.1, 40, 53, T3) // backstop after the jump
rail(35, 50, 39.7, 40.1, T3)
g.spawn("checkpoint", { at: [43, T3, 46.5], tag: "checkpoint" })
g.spawn("gem", { at: [34, T2 + 2, 44 + H], tag: "pickup", value: 3, color: "gold", spin: 120 })

// ---- Turn back to +Z: down ramp, a bar, then a zig-zag
g.spawn("ramp", { at: [43, T3 - 3, 59], size: [W, 3, 12], rot: 180, color: "slate" })
coins([43, 55], [43, 63], 3, T3 - 0.5, T3 - 2.5)
const T4 = T3 - 3
slab(43 - H, 43 + H, 65, 75, T4)
rail(43 - H - 0.15, 43 - H + 0.15, 65, 75, T4)
rail(43 + H - 0.15, 43 + H + 0.15, 65, 81, T4)
spinner(43, 70, T4, -barSpeed * 1.2)
// zig-zag: jog left
slab(30, 46, 75, 81, T4)
rail(36, 46, 80.85, 81.15, T4)
rail(30, 40, 74.85, 75.15, T4)
rail(29.85, 30.15, 75, 95, T4)
g.spawn("checkpoint", { at: [43, T4, 78], tag: "checkpoint" })
slab(30, 36, 81, 95, T4)
rail(35.85, 36.15, 81, 95, T4)
spinner(33, 88, T4, barSpeed * 1.4)
coins([40, 78], [33, 78], 3, T4)
coins([33, 83], [33, 93], 3, T4)

// ---- Final stretch to the goal island
g.spawn("ramp", { at: [33, T4 - 2, 101], size: [W, 2, 12], rot: 180, color: "slate" })
const T5 = T4 - 2
g.spawn("floating_island", { at: [33, T5, 113], params: { radius: 7, depth: 6 } })
g.spawn("flag", { at: [33, T5, 115], tag: "goal" })

// ---- Scenery: clouds and floating islands around the course
for (let i = 0; i < 18; i++) {
  g.spawn("cloud", { at: [g.rand(-40, 80), g.rand(-2, 28), g.rand(-20, 130)], scale: g.rand(1.5, 3.5), body: "none" })
}
for (const [x, y, z] of [[-18, 8, 20], [22, 4, 18], [65, 10, 40], [12, 6, 80], [60, 2, 100]]) {
  g.spawn("floating_island", { at: [x, y, z], params: { radius: 4, depth: 5 } })
  g.spawn("tree", { at: [x, y, z] })
}

// ---- Player
g.spawn("marble", { at: [0, TOP + 0.6, 0], size: 1, control: "marble", tag: "player", glass: true, color: "sky" })
g.lives = 5
g.metric("progress", () => g.player.z)
g.music("calm")
