g.title("Space Run", { goal: "Dodge the asteroids and dock with the space station" })
g.world({ sky: "space", ground: false, bloom: 0.6, clouds: false, decor: false, killY: -200 })

const density = g.tune("asteroids", 55, { min: 30, max: 140 })
const fieldLength = g.tune("distance", 360, { min: 200, max: 600 })

const ship = g.spawn("spaceship", { at: [0, 20, -20], control: { type: "flyer", speed: 16 }, tag: "player", params: { color: "sky" } })
const rad = d => d * Math.PI / 180

// Backdrop planets
g.spawn("planet", { at: [-160, 40, fieldLength * 0.6], size: 90, params: { variant: 0 }, body: "none" })
g.spawn("planet", { at: [140, -30, fieldLength + 120], size: 50, params: { variant: 2 }, body: "none" })

// Asteroid field: a tube of rocks between the start and the station
for (let i = 0; i < density; i++) {
  const z = g.rand(20, fieldLength - 70)
  const a = g.rand(360), r = g.rand(0, 22)
  const at = [Math.cos(rad(a)) * r, 20 + Math.sin(rad(a)) * r * 0.7, z]
  const size = g.rand(2.5, 7)
  const rock = g.spawn("asteroid", { at, size, tag: "hazard", spin: g.rand(-40, 40), seed: i, params: { color: g.pick(["slategray", "dimgray", "rosybrown"]) } })
  if (g.chance(0.3)) g.tween(rock, { move: [g.rand(-6, 6), g.rand(-3, 3), 0] }, { time: g.rand(2, 4), ease: "sineInOut", loop: "yoyo" })
}
// Decorative rocks outside the lane
for (let i = 0; i < 60; i++) {
  const z = g.rand(-20, fieldLength + 40), a = g.rand(360), r = g.rand(40, 90)
  g.spawn("asteroid", { at: [Math.cos(rad(a)) * r, 20 + Math.sin(rad(a)) * r, z], size: g.rand(5, 16), spin: g.rand(-15, 15), seed: 100 + i, body: "none" })
}

// Energy cells along the way
for (let i = 1; i <= 8; i++) {
  const z = i * (fieldLength - 40) / 9
  g.spawn("gem", { at: [Math.sin(i * 1.3) * 8, 20 + Math.cos(i * 0.9) * 4, z], size: 1.5, tag: "pickup", spin: 120, bob: 0.3, emissive: 1.5, params: { color: "cyan" } })
}

// Checkpoint beacons: a crash respawns you at the last one you passed
for (let i = 1; i <= 2; i++) {
  g.spawn("torus", { at: [0, 20, i * (fieldLength - 70) / 3], size: [14, 1, 14], rot: [90, 0, 0], color: "orange", emissive: 1, tag: "checkpoint", body: "sensor" })
}

// The space station and its docking zone
g.spawn("space_station", { at: [0, 20, fieldLength + 20], size: 26 })
g.spawn("sphere", { at: [0, 20, fieldLength], size: 14, color: "lime", emissive: 1.2, glass: true, tag: "goal", label: "DOCK" })
g.light([0, 20, fieldLength], { color: "lime", intensity: 4, range: 30 })

ship.onHit(() => { g.shake(0.5); g.fx("debris", ship.pos); g.sfx("small_explosion"); g.flash("red", 0.15, 0.4) })
g.onUpdate(() => {
  const left = Math.max(0, Math.round(fieldLength - ship.z))
  g.ui.text("Station " + left + " m", { at: "bottom", y: -30, size: 26 })
  g.metric("distance_left", left)
})
// Playtest pilot: head for the dock, sidestep the nearest rock ahead
g.bot(() => {
  const p = g.player
  if (!p) return { move: [0, 0] }
  let aim = [0, 20, fieldLength]
  let worst = null, worstD = 1e9
  for (const r of g.all("hazard")) {
    const dz = r.z - p.z
    if (dz < -2 || dz > 30) continue
    const lat = Math.hypot(r.x - p.x, r.y - p.y)
    if (lat < 9 && dz < worstD) { worst = r; worstD = dz }
  }
  if (worst) {
    const ox = p.x - worst.x || 1, oy = p.y - worst.y || 1, l = Math.hypot(ox, oy)
    aim = [p.x + ox / l * 12, p.y + oy / l * 12, p.z + 15]
  }
  const want = Math.atan2(aim[0] - p.x, aim[2] - p.z) * 180 / Math.PI
  let dy = ((want - p.yaw + 540) % 360) - 180
  return { move: [g.clamp(-dy / 20, -1, 1), g.clamp((aim[1] - p.y) / 4, -1, 1)] }
})

g.countdown(90, () => g.lose("Oxygen ran out"))
g.music("epic")
