g.title("Starhopper", { goal: "Fly through the asteroid field and dock at the space station" })
g.world({ sky: "space", ground: false, clouds: false, killY: -200, bloom: 0.6 })

const LENGTH = g.tune("length", 360, { min: 200, max: 500 })
const ROCKS = g.tune("rocks", 70, { min: 20, max: 140 })
const SPEED = g.tune("speed", 16, { min: 10, max: 24 })

const ship = g.spawn("spaceship", {
  at: [0, 30, 0], control: { type: "flyer", speed: SPEED }, tag: "player", health: 3, color: "sky",
})

// Backdrop: planets and a satellite far away
g.spawn("planet", { at: [-140, 10, 220], size: 90, params: { variant: 0 } })
g.spawn("planet", { at: [160, 80, 420], size: 50, params: { variant: 2 } })
g.spawn("satellite", { at: [25, 42, 120], size: 5 })

// The space station waiting at the end
const station = g.spawn("space_station", { at: [0, 30, LENGTH + 30], size: 26, tag: "goal", light: { color: "cyan", range: 40 } })
g.spawn("torus", { at: [0, 30, LENGTH + 14], params: { size: [14, 1, 14], thickness: 0.4 }, rot: [90, 0, 0], color: "lime", emissive: 1.5, body: "none" })

// Asteroid field: a tube of rocks along the route, clearing near start and station
const rnd = (a, b) => g.rand(a, b)
for (let i = 0; i < ROCKS; i++) {
  const z = rnd(40, LENGTH - 10)
  const ang = rnd(0, Math.PI * 2)
  const r = rnd(0, 22)
  const size = rnd(2.5, 7)
  const rock = g.spawn("asteroid", {
    at: [Math.cos(ang) * r, 30 + Math.sin(ang) * r * 0.7, z],
    size, tag: "hazard", body: "kinematic", spin: rnd(-40, 40),
    params: { seed: i }, color: g.pick(["slate", "stone", "brown", "wood"]),
  })
  if (g.chance(0.35)) {
    const dx = rnd(5, 12) * (g.chance(0.5) ? 1 : -1)
    g.tween(rock, { x: rock.x + dx }, { time: rnd(2.5, 5), ease: "sineInOut", loop: "yoyo" })
  }
}
// Decorative outer rocks for depth (no collision)
for (let i = 0; i < 90; i++) {
  const ang = rnd(0, Math.PI * 2), r = rnd(40, 90)
  g.spawn("asteroid", { at: [Math.cos(ang) * r, 30 + Math.sin(ang) * r * 0.6, rnd(-20, LENGTH + 60)], size: rnd(3, 12), body: "none", spin: rnd(-20, 20), params: { seed: 200 + i }, color: "slate" })
}

// Energy cells along a weaving route
const route = (t) => [Math.sin(t * 0.9) * 10, 30 + Math.sin(t * 1.7) * 5, 30 + t * (LENGTH - 50) / 9]
for (let i = 0; i < 10; i++) g.spawn("gem", { at: route(i), size: 1.4, tag: "pickup", color: "cyan", emissive: 2, spin: 120 })

ship.onHit(() => { g.shake(0.5); g.flash("red", 0.15, 0.4); g.sfx("explosion", { volume: 0.6 }) })
let invuln = 0
g.onTouch("player", "hazard", (p, rock) => {
  if (g.time < invuln) return
  invuln = g.time + 1.2
  g.fx("debris", rock.pos)
  p.flash("red", 0.3)
  p.damage(1, rock)
})

// Keep the ship inside the field
g.onUpdate(() => {
  if (g.state !== "playing") return
  const d = Math.hypot(ship.x, ship.y - 30)
  if (d > 40) {
    // steer the ship back toward the field
    ship.x *= 0.99; ship.y = 30 + (ship.y - 30) * 0.99
    ship.yaw += (g.angle(ship.pos, [0, ship.y, ship.z + 40]) - ship.yaw) * 0.08
    g.ui.text("Return to the route!", { at: "center", y: -80, size: 30, color: "orange" })
  }
  if (ship.z < -10) ship.z = -10
  const left = Math.max(0, Math.round(station.z - ship.z))
  g.ui.text("Station: " + left + " m", { at: "top", y: 40, size: 26, color: "cyan" })
  g.metric("progress", ship.z / station.z)
})

g.countdown(90, () => g.lose("Out of fuel"))
g.music("epic")
