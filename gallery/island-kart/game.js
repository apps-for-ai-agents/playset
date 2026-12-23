g.title("Island Kart", { goal: "Beat five rivals over three laps around the tropical island" })
g.world({ sky: "golden", terrain: "island" })
const track = g.track({ size: 55 })
g.race({ laps: 3, rivals: 5, skill: [0.8, 0.9] })

// Tropical dressing: palms dominate, with bushes, flowers and rocks
g.scatter(["palm", "palm", "palm", "bush", "flowers", "rock"], { count: 200 })

// Boost pads spaced around the lap (skipping the start straight)
const PADS = g.tune("boost_pads", 6, { min: 0, max: 10 })
const BOOST = g.tune("boost_power", 1.35, { min: 1, max: 1.8 })   // speed multiplier
const BOOST_TIME = g.tune("boost_time", 1.2, { min: 0.3, max: 3 })
const pts = track.points
for (let i = 0; i < PADS; i++) {
  const idx = Math.floor(pts.length * (i + 0.6) / (PADS + 0.2)) % pts.length
  const [x, y, z] = pts[idx]
  g.spawn("cylinder", {
    at: [x, y + 0.05, z], scale: [8, 0.08, 8],
    color: "cyan", emissive: 1.5, tag: "boost", body: "sensor",
  })
}

// Drive over a pad for a burst of speed (player and rivals alike)
const boostUntil = new Map()   // kart -> time boost ends
const boostSpeed = new Map()   // kart -> speed to hold during boost
g.onTouch("racer", "boost", (a, b) => {
  const k = a && a.has && a.has("racer") ? a : b
  if ((boostUntil.get(k) || 0) > g.time) return
  boostUntil.set(k, g.time + BOOST_TIME)
  boostSpeed.set(k, Math.max(g.len(k.vel), 18) * BOOST)
  if (k.has("player")) {
    g.sfx("boost")
    g.fx("boost_flame", k.pos)
    g.fx("speed_lines", k.pos)
    g.camera.shake(0.3)
  }
})

// Hold the boosted speed along the kart's heading while the boost lasts
g.onUpdate(() => {
  for (const [k, until] of boostUntil) {
    if (!k.alive || g.time > until) continue
    const f = k.forward
    const v = boostSpeed.get(k)
    k.vel = [f[0] * v, k.vel[1], f[2] * v]
    if (k.has("player") && g.frame % 4 === 0) g.fx("boost_flame", k.pos)
  }
})

g.music("racing")
