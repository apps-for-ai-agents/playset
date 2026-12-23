g.title("Bunny Bop", {
  goal: "Bop 25 bunnies before they eat all the carrots",
  controls: "Click bunny bop it",
})
g.world({ sky: "golden", ground: "grass", decor: false })
g.camera.fixed([0, 12, 11], [0, 0, 0.8])

const GOAL = g.tune("goal", 25, { min: 15, max: 50 })
const stay = g.tune("stay", 2.4, { min: 0.8, max: 3 })        // seconds a bunny waits before going for a carrot
const every = g.tune("every", 1.7, { min: 0.6, max: 2.5 })     // seconds between bunnies at the start

// --- garden: 3x3 burrows in soil plots, carrots planted between them
const holes = []
for (const x of [-4, 0, 4]) for (const z of [-4, 0, 4]) {
  g.spawn("soil", { at: [x, 0, z], size: [2.6, 0.3, 2.6] })
  g.spawn("cylinder", { at: [x, 0.3, z], size: [1.2, 0.04, 1.2], color: "#2a1a10" })
  holes.push({ x, z, busy: false })
}
const carrots = []
for (const x of [-6, -2, 2, 6]) for (const z of [-4, 0, 4]) {
  carrots.push(g.spawn("carrot", { at: [x, 0.3, z], size: 1.5, params: { stage: 3 }, rot: g.rand(360) }))
}

// fence, scarecrow and a bit of farm around
for (let i = -3; i <= 3; i++) {
  g.spawn("fence", { at: [i * 3.1, 0, -8], size: 3.1 })
  if (Math.abs(i) <= 2) g.spawn("fence", { at: [-9.5, 0, i * 3.1], size: 3.1, rot: 90 }), g.spawn("fence", { at: [9.5, 0, i * 3.1], size: 3.1, rot: 90 })
}
g.spawn("scarecrow", { at: [-8, 0, -6.5], rot: 30 })
g.spawn("barn", { at: [11, 0, -15], rot: -20 })
g.spawn("windmill", { at: [-14, 0, -18] })
g.spawn("watering_can", { at: [8, 0, 7], rot: -40 })
g.scatter(["tree", "bush", "flowers", "grass", "rock"], { count: 90, area: [-40, -45, 40, 10], avoid: [[-11, -10, 11, 10]] })

g.hud({ score: true, scoreLabel: "Bopped" })
g.music("cozy")

let bopped = 0
const alive = () => carrots.filter((c) => c.alive && !c.data.taken)

function popBunny() {
  if (g.state !== "playing") return
  const free = holes.filter((h) => !h.busy)
  if (!free.length) return
  const h = g.pick(free)
  h.busy = true
  const b = g.spawn("bunny", { at: [h.x, -1.2, h.z], size: 1.3, rot: g.rand(-30, 30), tag: "target" })
  b.data.hole = h
  g.sfx("pop", { volume: 0.4, pitch: g.rand(0.9, 1.3) })
  b.moveTo([h.x, 0.25, h.z], { time: 0.25, ease: "backOut" })
  g.fx("dust", [h.x, 0.3, h.z])
  const wait = Math.max(1.2, stay - bopped * 0.02)
  g.after(wait, () => goEat(b))
}

function goEat(b) {
  if (!b.alive || b.data.bopped || g.state !== "playing") return
  const list = alive()
  if (!list.length) return
  let c = list[0]
  for (const k of list) if (g.distXZ(k.pos, b.pos) < g.distXZ(c.pos, b.pos)) c = k
  c.data.taken = true
  b.data.eating = c
  b.data.hole.busy = false
  b.lookAt(c)
  b.moveTo([c.x, 0.3, c.z], { time: 0.9, ease: "quadInOut" })
  g.after(0.9, () => {
    if (!b.alive || b.data.bopped) { if (c.alive) c.data.taken = false; return }
    if (!c.alive) return
    g.sfx("harvest")
    g.popup(c.pos, "Chomp!", "orange")
    g.fx("leaves", c.pos)
    c.tween({ scale: 0.01 }, { time: 0.4, then: () => c.destroy() })
    b.tween({ scale: 0.01 }, { time: 0.4, delay: 0.3, then: () => b.destroy() })
    b.untag("target")
    g.shake(0.2)
    g.after(0.5, () => {
      if (g.state === "playing" && alive().length === 0) g.lose("The bunnies ate every carrot!")
    })
  })
}

g.onClick((e, point) => {
  // forgiving mallet: a click near a bunny still bops it
  if ((!e || !e.alive || !e.has("target")) && point) {
    const n = g.nearest("target", point)
    if (n && g.distXZ(n.pos, point) < 1.6) e = n
  }
  if (!e || !e.alive || !e.has("target")) { g.sfx("click", { volume: 0.3 }); return }
  e.untag("target")
  e.data.bopped = true
  if (!e.data.eating) e.data.hole.busy = false
  else e.data.eating.data.taken = false
  bopped++
  g.score = bopped
  g.sfx("hit")
  g.fx("hit", e.pos)
  g.fx("sparkle", e.pos)
  g.popup(e.pos, "Bop!", "gold")
  e.squash(0.5)
  e.tween({ scale: 0.01 }, { time: 0.2, then: () => e.destroy() })
  if (bopped >= GOAL) g.win("The garden is safe!")
})

// spawn loop: speeds up as you bop
let timer = 1.5
g.onUpdate((dt) => {
  if (g.state !== "playing") return
  timer -= dt
  if (timer <= 0) {
    popBunny()
    if (bopped > 15 && g.chance(0.2)) g.after(0.25, popBunny)
    timer = Math.max(0.9, every - bopped * 0.02)
  }
  g.ui.text("Carrots " + alive().length + " / " + carrots.length, { at: "top-right", size: 28 })
  g.ui.text("Goal " + GOAL, { at: "top-right", y: 34, size: 20 })
  g.metric("carrots", alive().length)
})
