g.title("Drift Dock", { goal: "Dock at the station" })
g.world({ sky: "space", ground: false, clouds: false, decor: false, killY: -200 })
const ship = g.spawn("spaceship", { at: [0, 20, 0], control: { type: "flyer", speed: 16 }, tag: "player" })
const station = g.spawn("space_station", { at: [0, 20, 140], size: 16, tag: "goal" })
g.onUpdate(() => {
  if (g.state !== "playing") return
  g.ui.text("Station: " + Math.max(0, Math.round(station.z - ship.z)) + " m", { at: "top", y: 40 })
})
g.countdown(90, () => g.lose("Out of fuel"))
