// Lakeside Lanterns — a cozy dusk stroll.
// Walk around the lake and light every lantern before night falls.

g.title("Lakeside Lanterns", { goal: "Light every lantern around the lake before night falls" })
g.world({ sky: "sunset", ground: "grass" })
g.music("cozy")

const DUSK = g.tune("dusk_seconds", 60, { min: 45, max: 180 })

// --- The lake -------------------------------------------------------------
g.spawn("cylinder", { at: [0, 0.03, 0], scale: [16, 0.06, 12], color: "water", glass: true })
// a ring of stones marks the shore so you walk around, not through
for (let i = 0; i < 28; i++) {
  const a = (i / 28) * Math.PI * 2
  g.spawn(i % 3 ? "rock_flat" : "rock", {
    at: [Math.cos(a) * 8.6, 0, Math.sin(a) * 6.6],
    scale: 0.7 + (i % 4) * 0.12,
  })
}
g.spawn("boat", { at: [2.5, 0.1, 1], rot: 30 })
for (const [x, z] of [[-3, -2], [-2.2, -1.4], [4, -3]]) g.spawn("duck", { at: [x, 0.05, z], ai: "wander" })

// a little wooden pier on the south shore
g.spawn("block", { at: [-4, 0.15, -6.2], scale: [1.6, 0.2, 3], color: "wood" })

// --- The village ----------------------------------------------------------
const houses = [
  ["house", -14, 8, 150], ["house_tall", -6, 13, 180], ["house", 5, 13.5, 190],
  ["hut", 13, 9, 220], ["windmill", 17, -2, 260], ["barn", 13, -11, 320],
  ["house", -15, -4, 100], ["house_tall", -20, -16, 40], ["market_stall", 3, -11.5, 0],
]
for (const [kind, x, z, rot] of houses) g.spawn(kind, { at: [x, 0, z], rot })
g.spawn("well", { at: [-8, 0, -10] })
g.spawn("bench", { at: [0, 0, -8.6], rot: 0 })
g.spawn("bench", { at: [-1, 0, 8.4], rot: 180 })
g.spawn("sign", { at: [2.5, 0, -16] })

// trees and flowers around the edges
const trees = [[-20, 14], [-20, 0], [-24, -8],[-8, 20], [8, 20], [20, 14], [22, 6], [21, -12],
  [0, 19], [-17, 16], [16, 17], [-4, -19], [10, -18], [-14, -18], [18, -18]]
for (const [x, z] of trees) g.spawn((x + z) % 2 ? "pine" : "birch", { at: [x, 0, z] })
g.scatter(["flowers", "grass", "bush", "mushroom"], { count: 45, area: [-22, -20, 22, 20] })

// --- Lanterns -------------------------------------------------------------
const spots = [
  [0, -10], [-6, -8.5], [6, -8.5], [-10.5, -1], [10.5, 1], [-7, 8.5],
  [2, 9.5], [9, 6.5], [-11, 11], [10, -14], [-17, -9], [16, 3],
]
const lanterns = []
for (const [x, z] of spots) {
  const l = g.spawn("lamp", { at: [x, 0, z], tag: "interact", color: "charcoal", emissive: 0 })
  lanterns.push(l)
}
const total = lanterns.length
let lit = 0

const player = g.spawn("hero", { at: [0, 0, -14], control: "topdown", tag: "player" })
g.camera.follow(player)

g.onTouch("player", "interact", (p, lamp) => {
  if (lamp.has("lit")) return
  lamp.tag("lit")
  lamp.untag("interact")
  lamp.flash("gold", 0.6)
  lamp.color = "gold"
  lamp.emissive = 1
  g.light([lamp.x, lamp.y + 2.2, lamp.z], { color: "amber", range: 8, intensity: 2.5 })
  g.fx("sparkle", [lamp.x, lamp.y + 2, lamp.z])
  g.fx("embers", [lamp.x, lamp.y + 2, lamp.z])
  g.sfx("magic")
  g.score += 1
  lit++
  g.popup([lamp.x, lamp.y + 3, lamp.z], `${lit} / ${total}`, "gold")
  if (lit === total) {
    g.fx("confetti", player.pos)
    g.win("The whole village glows warm as night arrives")
  }
})

// --- Dusk turns to night --------------------------------------------------
let warned = false

g.onUpdate(() => {
  const t = g.clamp(g.time / DUSK, 0, 1)
  // the sky slowly darkens; lit lanterns push the gloom back a little
  g.ui.rect({ x: 0, y: 0, width: 1, height: 1, color: "navy", alpha: t * 0.5 * (1 - 0.4 * (lit / total)) })
  const left = Math.max(0, Math.ceil(DUSK - g.time))
  g.ui.text(`Lanterns ${lit} / ${total}    Night in ${left}s`, { at: "top", size: 22 })
  g.ui.bar(1 - t, { at: "bottom", color: "amber", width: 0.4 })
  if (!warned && left <= 15 && lit < total) {
    warned = true
    g.banner("The stars are coming out…", 2)
  }
  if (g.time >= DUSK && lit < total) g.lose("Night fell before every lantern was lit")
})

g.after(0.2, () => g.banner("Light the lanterns!", 3))
