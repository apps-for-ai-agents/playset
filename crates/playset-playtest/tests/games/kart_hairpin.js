g.title("Hairpin")
g.goal("Finish one lap")
g.world({ sky: "sunset", ground: "grass" })
const pts = []
for (let i = 0; i <= 10; i++) pts.push([-40 + i * 8, 0, 0])
for (let i = 1; i < 6; i++) { const a = Math.PI / 2 - i / 6 * Math.PI; pts.push([40 + Math.cos(a) * 2.5, 0, -2.5 + Math.sin(a) * 2.5]) }
for (let i = 0; i <= 10; i++) pts.push([40 - i * 8, 0, -5])
for (let i = 1; i < 6; i++) { const a = -Math.PI / 2 - i / 6 * Math.PI; pts.push([-40 + Math.cos(a) * 2.5, 0, -2.5 + Math.sin(a) * 2.5]) }
g.track({ points: pts, width: 6, closed: true })
g.laps(1)
const kart = g.spawn("box", { at: [-30, 0.5, 0], control: "kart", tag: "player", color: "red" })
g.camera.chase(kart)
