(() => {
  const ops = globalThis.__ops
  const updates = []
  const g = {
    title: (t) => ops.title(String(t)),
    color: (c) => ops.color(String(c)),
    spin: (s) => ops.spin(Number(s)),
    controls: (c) => ops.controls(c),
    onUpdate: (f) => { updates.push(f) },
    get time() { return ops.time() },
  }
  globalThis.g = g
  globalThis.__playsetTick = (dt) => { for (const f of updates) f(dt) }
})()
