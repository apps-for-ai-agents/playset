g.title("Dock Run", { goal: "Slip past the rocks and dock at the beacon" })
g.world({ sky: "space", ground: false, clouds: false, decor: false, killY: -200 })

const ship = g.spawn("spaceship", { at: [0, 20, 0], control: { type: "flyer", speed: 16 }, tag: "player" })

const rocks = [[0, 20, 45, 7], [5, 24, 70, 6], [-4, 17, 95, 7], [0, 21, 125, 8], [6, 18, 150, 6], [-5, 22, 170, 6]]
rocks.forEach(([x, y, z, size], i) => g.spawn("asteroid", { at: [x, y, z], size, seed: i, tag: "hazard" }))

g.spawn("block", { at: [-14, 8, 110], size: [18, 24, 4], color: "gray" })
g.spawn("block", { at: [14, 8, 110], size: [18, 24, 4], color: "gray" })

g.spawn("gem", { at: [14, 24, 40], tag: "pickup", size: 1.5 })
g.spawn("gem", { at: [-16, 14, 130], tag: "pickup", size: 1.5 })

g.spawn("sphere", { at: [0, 20, 200], size: 10, color: "lime", emissive: 1, tag: "goal" })

g.countdown(45, () => g.lose("Out of air"))
