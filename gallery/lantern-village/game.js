// Lantern Lake — light every lantern around the lakeside village before night falls.
g.title("Lantern Lake", { goal: "Light every lantern around the lake before night falls" })
g.world({ sky: "sunset", ground: "grass", fog: 0.25, bloom: 1.2, vignette: 0.4 })

const DUSK = g.tune("dusk_seconds", 75, { min: 50, max: 160 })

// ---- The lake: water surface, invisible shoreline walls, and a little pier ----
const L = 11 // half-size of the lake
const WY = 0.5 // water surface height
g.spawn("block", { at: [0, 0, 0], size: [L * 2, 0.05, L * 2], color: "#1d3a55", body: "none" })  // lake bed
g.spawn("water", { at: [0, WY, 0], size: [L * 2, 0, L * 2], color: "#3b6f9e" })
function wall(x0, z0, x1, z1) {
  const w = Math.max(Math.abs(x1 - x0), 0.4), d = Math.max(Math.abs(z1 - z0), 0.4)
  g.spawn("block", { at: [(x0 + x1) / 2, 0, (z0 + z1) / 2], size: [w, 2, d], visible: false })
}
wall(-L, L, L, L)          // north shore
wall(-L, -L, -L, L)        // west shore
wall(L, -L, L, L)          // east shore
wall(-L, -L, -1.9, -L)     // south shore, left of pier
wall(1.9, -L, L, -L)       // south shore, right of pier
wall(-1.9, -L, -1.9, -3)   // pier rails
wall(1.9, -L, 1.9, -3)
wall(-1.9, -3, 1.9, -3)    // end of pier
// keep the walk inside the village meadow
wall(-38, -38, 38, -38); wall(-38, 38, 38, 38); wall(-38, -38, -38, 38); wall(38, -38, 38, 38)
g.spawn("block", { at: [0, 0, -7.6], size: [3.4, 0.65, 9.3], color: "#8a5a35" })   // pier planks
g.spawn("ramp", { at: [0, 0, -14], size: [3.4, 0.65, 3.5], color: "#8a5a35" })    // step up onto the pier
// shore stones around the lake edge
for (let i = 0; i < 44; i++) {
  const side = i % 4, t = -L + ((i >> 2) / 10) * 2 * L
  const p = [[t, L + 0.6], [-L - 0.6, t], [L + 0.6, t], [t, -L - 0.6]][side]
  if (side === 3 && Math.abs(p[0]) < 2.6) continue
  g.spawn(g.pick(["rock_flat", "rock", "grass"]), { at: [p[0], 0, p[1]], scale: g.rand(0.5, 0.9), body: "none" })
}
g.spawn("boat", { at: [4, WY - 0.2, -3], rot: 30, scale: 0.9, body: "none" })
for (let i = 0; i < 4; i++) g.spawn("duck", { at: [g.rand(-7, 7), WY - 0.05, g.rand(0, 7)], ai: { type: "wander", radius: 3, speed: 0.6 }, body: "none" })

// ---- The village around the lake ----
const houses = [
  ["house", [-19, 16], 135], ["house_tall", [-6, 20], 180], ["house", [8, 21], 180],
  ["barn", [21, 15], 225], ["house", [21, -3], 270], ["hut", [27, -22], 315],
  ["house", [-21, -2], 90], ["house_tall", [-23, -22], 45], ["market_stall", [-6, -19], 0],
  ["market_stall", [7, -19], 0],
]
for (const [p, [x, z], r] of houses) g.spawn(p, { at: [x, 0, z], rot: r })
g.spawn("well", { at: [14, 0, -13] })
g.spawn("windmill", { at: [-28, 0, 26], rot: 135 })
g.spawn("bench", { at: [-4, 0, -13], rot: 0 })
g.spawn("bench", { at: [4, 0, -13], rot: 0 })
g.spawn("cat", { at: [-13, 0, -12], ai: { type: "wander", radius: 3, speed: 1 } })
g.spawn("dog", { at: [15, 0, 8], ai: { type: "wander", radius: 4, speed: 1.4 } })
for (let i = 0; i < 6; i++) g.spawn("fence", { at: [-28 + i * 2.2, 0, -8], body: "none" })

// ---- Lanterns ----
g.model("lantern_post", [
  { prefab: "cylinder", size: [0.18, 2.4, 0.18], color: "#3a2a20" },
  { prefab: "box", at: [0, 2.35, 0], size: [0.6, 0.1, 0.6], color: "#2a2018" },
  { prefab: "box", at: [0, 3.0, 0], size: [0.7, 0.12, 0.7], color: "#2a2018" },
  { prefab: "cone", at: [0, 3.06, 0], size: [0.8, 0.35, 0.8], color: "#2a2018" },
])
const spots = [
  [-13, 13], [0, 13.5], [13, 13], [14, 0], [13, -13], [3.2, -13.2],
  [-13, -13], [-14, 0], [-14, 22], [24, 6], [0, -24], [-26, -12],
]
const lanterns = []
for (const [x, z] of spots) {
  const base = x === 0 && z === -3.8 ? 0.65 : 0
  g.spawn("lantern_post", { at: [x, base, z], body: "none" })
  const glow = g.spawn("sphere", { at: [x, base + 2.68, z], size: 0.45, color: "#6b6258", emissive: 0, body: "none" })
  const spark = g.spawn("sphere", { at: [x, base + 0.6, z], size: 2.2, tag: "pickup", visible: false })
  spark.data.glow = glow
  if (base > 0) spark.tag("pier")
  lanterns.push(glow)
}

// ---- Player ----
const hero = g.spawn("hero", { at: [0, 0, -18], rot: 0, control: "topdown", tag: "player" })
g.spawn("torch", { parent: hero, at: [0.35, 1.1, 0.2], scale: 0.5, body: "none" })

g.scatter({ tree: 3, pine: 2, birch: 2, bush: 2, flowers: 3, mushroom: 1 }, {
  count: 160, area: [-45, -45, 45, 45], avoid: [[-L - 2, -L - 2, L + 2, L + 2], "player", { x: 0, z: -16, radius: 4 }], clear: 1.5,
})
g.scatter("flowers", { count: 60, area: [-26, -26, 26, 26], avoid: [[-L - 1, -L - 1, L + 1, L + 1]] })

// ---- Lighting a lantern ----
let lit = 0
const total = spots.length
hero.onTouch("pickup", (s) => {
  const glow = s.data.glow
  s.destroy()
  lit++
  glow.tween({ color: "#ffcf6b", emissive: 2.5, scale: 1.25 }, { time: 0.5, ease: "backOut" })
  g.light([glow.x, glow.y, glow.z], { color: "#ffb347", intensity: 3, range: 9 })
  g.fx("embers", glow.pos, { color: "orange", count: 24 })
  g.fx("sparkle", glow.pos)
  g.sfx("coin", { pitch: 0.8 + lit * 0.05 })
  g.popup(glow.pos, lit + " / " + total, "#ffd27a")
  g.score = lit
  if (lit === total) {
    g.sfx("win")
    g.fx("confetti", hero.pos)
    g.after(0.8, () => g.win("The village glows warm all night"))
  }
})

g.hud({ scoreLabel: "Lanterns" })
g.countdown(DUSK, () => g.lose("Night fell before the lanterns were lit"))
g.music("cozy")
g.after(0.3, () => g.banner("Dusk is falling... light the lanterns!", 2.5))
g.after(DUSK - 20, () => { if (g.state === "playing") g.banner("The sun is almost gone!", 2) })

// Dusk deepens: a soft blue veil thickens as time runs out
g.onUpdate(() => {
  const t = g.clamp(1 - g.timeLeft / DUSK, 0, 1)
  g.ui.rect({ at: "center", w: 4000, h: 3000, color: "#2a1d5e", alpha: 0.12 + t * 0.45 })
  g.ui.text("Lanterns lit " + lit + " / " + total, { at: "bottom", y: -30, size: 26, color: "#ffd27a" })
  g.metric("lit", lit)
})
