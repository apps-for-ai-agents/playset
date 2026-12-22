class PlaysetAudioProcessor extends AudioWorkletProcessor {
  constructor(options) {
    super();
    const o = options.processorOptions || {};
    this.ex = null;
    this.mem = null;
    this.pending = [];
    try {
      const mod = o.module instanceof WebAssembly.Module ? o.module : new WebAssembly.Module(o.wasm);
      const inst = new WebAssembly.Instance(mod, {});
      this.ex = inst.exports;
      this.ex.psa_init(sampleRate, (o.seed >>> 0) || 1);
      this.port.postMessage({ ready: true, sampleRate });
    } catch (e) {
      this.port.postMessage({ error: String(e) });
    }
    this.port.onmessage = (e) => {
      if (typeof e.data === "string") this.pending.push(e.data);
    };
  }

  push(text) {
    const n = text.length;
    if (n === 0) return;
    const ptr = this.ex.psa_cmd_buf(n);
    const bytes = new Uint8Array(this.ex.memory.buffer, ptr, n);
    for (let i = 0; i < n; i++) {
      const c = text.charCodeAt(i);
      bytes[i] = c < 128 ? c : 63;
    }
    this.ex.psa_cmd(n);
  }

  process(inputs, outputs) {
    const out = outputs[0];
    if (!this.ex || !out || out.length === 0) return true;
    if (this.pending.length) {
      const text = this.pending.join("");
      this.pending.length = 0;
      this.push(text);
    }
    const frames = out[0].length;
    const ptr = this.ex.psa_render(frames);
    const buf = new Float32Array(this.ex.memory.buffer, ptr, frames * 2);
    out[0].set(buf.subarray(0, frames));
    if (out.length > 1) out[1].set(buf.subarray(frames, frames * 2));
    return true;
  }
}

registerProcessor("playset-audio", PlaysetAudioProcessor);
