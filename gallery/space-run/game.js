g.title("Asteroid Run", {
  goal: "Fly through the asteroid field and dock at the space station",
})
g.world({ sky: "space", ground: false, gravity: 0, killY: -200, bloom: 0.6 })

const FIELD = g.tune("field_length", 260, { min: 160, max: 400 })
const DENSITY = g.tune("asteroids", 90, { min: 30, max: 180 })
const LANE = g.tune("lane_width", 9, { min: 5, max: 16 })

// A winding safe lane from the start to the station; fuel cells mark it.
const lane = (z) => [Math.sin(z * 0.018) * 14, 20 + Math.sin(z * 0.03) * 5, z]

const ship = g.spawn("spaceship", {
  at: [0, 20, -40], control: { type: "flyer", speed: 16 }, tag: "player", health: 3,
})
g.health = 3; g.maxHealth = 3

// Asteroids: hazards scattered around the lane, slowly tumbling.
for (let i = 0; i < DENSITY; i++) {
  const z = g.rand(-5, FIELD - 15)
  const c = lane(z)
  let ox, oy
  do { ox = g.rand(-30, 30); oy = g.rand(-16, 16) } while (Math.hypot(ox, oy) < LANE)
  const s = g.rand(2.5, 7)
  g.spawn("asteroid", {
    at: [c[0] + ox, c[1] + oy, z], size: s, seed: i, rot: [g.rand(360), g.rand(360), 0],
    spin: g.rand(-40, 40), tag: "hazard",
  })
}
// Drifting asteroids that sweep back and forth across the safe lane.
const DRIFT = g.tune("drift_speed", 9, { min: 3, max: 18 })
const DRIFTERS = g.tune("drifters", 14, { min: 4, max: 30 })
const drifters = []
for (let i = 0; i < DRIFTERS; i++) {
  const z = 20 + (i + 0.5) * (FIELD - 40) / DRIFTERS
  const c = lane(z), vertical = i % 3 === 2, w = 16
  const rock = g.spawn("asteroid", {
    at: c, size: g.rand(4, 6.5), seed: 300 + i, color: "sienna", spin: 60, tag: "hazard", body: "kinematic",
  })
  drifters.push({ rock, c, vertical, w: vertical ? w * 0.6 : w, phase: g.rand(6.28), rate: DRIFT * g.rand(0.8, 1.2) / w })
}
g.onUpdate(() => {
  for (const d of drifters) {
    const o = Math.sin(g.time * d.rate + d.phase) * d.w
    d.rock.pos = d.vertical ? [d.c[0], d.c[1] + o, d.c[2]] : [d.c[0] + o, d.c[1], d.c[2]]
  }
})
// Big background rocks and a planet for scenery.
for (let i = 0; i < 25; i++) {
  const z = g.rand(-20, FIELD + 40), side = g.chance(0.5) ? 1 : -1
  g.spawn("asteroid", { at: [side * g.rand(50, 90), g.rand(-20, 60), z], size: g.rand(8, 18), seed: 100 + i, body: "none" })
}
g.spawn("planet", { at: [-140, -30, FIELD * 0.6], size: 120, params: { variant: 0 }, body: "none" })
g.spawn("planet", { at: [120, 70, FIELD + 120], size: 40, params: { variant: 3 }, body: "none" })

// Fuel cells along the safe lane.
for (let z = 15; z < FIELD - 20; z += 18) {
  g.spawn("gem", { at: lane(z), size: 1.4, color: "cyan", emissive: 1.5, spin: 120, tag: "pickup" })
}

// The space station at the end of the field.
const end = lane(FIELD + 20)
g.spawn("space_station", { at: end, size: 28, body: "none" })
g.spawn("portal", { at: [end[0], end[1] - 5, end[2] - 16], size: 10, color: "lime", tag: "goal" })
g.light(end, { color: "lightcyan", intensity: 4, range: 60 })
// The whole docking approach counts: a wide invisible zone in front of the station.
g.spawn("block", { at: [end[0], end[1] - 20, end[2] - 14], size: [44, 40, 6], visible: false, tag: "goal" })
g.onUpdate(() => {
  if (g.state === "playing" && ship.z > end[2] + 25) g.lose("You flew past the station")
})

let lastHit = -9
g.onTouch("player", "hazard", (p, rock) => {
  if (g.time - lastHit < 1.2) return
  lastHit = g.time
  p.damage(1, rock)
  p.flash("red", 0.2)
  g.shake(0.5)
  g.fx("debris", rock.pos)
  g.sfx("small_explosion")
})
g.onWin(() => g.fx("confetti", ship.pos))

g.hud({ scoreLabel: "Fuel cells" })
g.music("epic")
g.countdown(70, () => g.lose("Out of oxygen"))
g.metric("progress", () => ship.z)
