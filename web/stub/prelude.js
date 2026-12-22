(() => {
  const ops = globalThis.__ops
  const handlers = new Map()
  const updates = []
  const wrap = (id) => (typeof id === 'number' ? new Entity(id) : null)
  class Entity {
    constructor(id) { this.id = id }
    get pos() { return ops.get(this.id, 'pos') }
    set pos(v) { ops.set(this.id, 'pos', v) }
    get alive() { return !!ops.alive(this.id) }
    destroy() { ops.destroy(this.id) }
    onTouch(tag, fn) { handlers.set(ops.on('touch', this.id, tag), (a, b) => fn(wrap(b))) }
  }
  const g = {
    title: (t) => ops.title(String(t)),
    goal: (t) => ops.goal(String(t)),
    world: (o) => ops.world(o || {}),
    spawn: (prefab, o) => wrap(ops.spawn(prefab, o || {})),
    light: (at, o) => ops.light(at, o || {}),
    camera: {
      follow: (e, o) => ops.camera('follow', e.id, o || {}),
      orbit: (t, o) => ops.camera('orbit', t && t.id !== undefined ? t.id : t, o || {}),
      fixed: (t, o) => ops.camera('fixed', t, o || {}),
    },
    onUpdate: (f) => { updates.push(f) },
    after: (s, f) => { handlers.set(ops.timer(s), f) },
    every: (s, f) => { handlers.set(ops.timer(s, s), f) },
    win: (m) => ops.win(String(m || '')),
    lose: (m) => ops.lose(String(m || '')),
  }
  globalThis.g = g
  globalThis.__playsetTick = () => {
    const r = ops.begin()
    for (let i = 3; i + 3 < r.length; i += 4) {
      const h = handlers.get(r[i])
      if (h) h(r[i + 1], r[i + 2], r[i + 3])
    }
    if (r[0]) for (const f of updates) f(r[1])
    ops.end()
  }
})()
