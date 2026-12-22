g.title("Blocked Track", { goal: "Win the 2-lap race" })
g.world({ sky: "day" })
const t = g.track({ size: 40 })
const a = t.points[Math.floor(t.points.length / 2)]
const b = t.points[Math.floor(t.points.length / 2) + 1]
g.spawn("block", { at: [a[0], 0, a[2]], size: [16, 3, 1], rot: Math.atan2(b[0] - a[0], b[2] - a[2]) * 180 / Math.PI, color: "stone" })
g.race({ laps: 2, rivals: 3 })
