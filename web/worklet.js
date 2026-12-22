class PlaysetOut extends AudioWorkletProcessor {
  constructor() {
    super()
    this.q = []
    this.off = 0
    this.played = 0
    this.n = 0
    this.port.onmessage = (e) => { this.q.push(e.data) }
  }

  process(_inputs, outputs) {
    const out = outputs[0]
    const L = out[0]
    const R = out[1] || out[0]
    let i = 0
    while (i < L.length && this.q.length) {
      const b = this.q[0]
      while (i < L.length && this.off < b.length) {
        L[i] = b[this.off]
        R[i] = b[this.off + 1]
        i++
        this.off += 2
      }
      if (this.off >= b.length) {
        this.q.shift()
        this.off = 0
      }
    }
    this.played += i
    for (; i < L.length; i++) {
      L[i] = 0
      R[i] = 0
    }
    if (++this.n % 4 === 0) this.port.postMessage(this.played)
    return true
  }
}

registerProcessor('playset-out', PlaysetOut)
