export class PlaysetAudioHost {
  constructor(wasmBytes, workletSource, seed = 1) {
    this.wasmBytes = wasmBytes;
    this.workletSource = workletSource;
    this.seed = seed;
    this.ctx = null;
    this.node = null;
    this.queue = [];
    this.starting = null;
  }

  async start() {
    if (this.starting) return this.starting;
    this.starting = (async () => {
      const Ctx = globalThis.AudioContext || globalThis.webkitAudioContext;
      this.ctx = new Ctx({ latencyHint: "interactive" });
      const url = URL.createObjectURL(new Blob([this.workletSource], { type: "text/javascript" }));
      await this.ctx.audioWorklet.addModule(url);
      URL.revokeObjectURL(url);
      this.node = new AudioWorkletNode(this.ctx, "playset-audio", {
        numberOfInputs: 0,
        numberOfOutputs: 1,
        outputChannelCount: [2],
        processorOptions: { wasm: this.wasmBytes, seed: this.seed },
      });
      this.node.connect(this.ctx.destination);
      if (this.ctx.state !== "running") await this.ctx.resume();
      if (this.queue.length) {
        this.node.port.postMessage(this.queue.join(""));
        this.queue.length = 0;
      }
    })();
    return this.starting;
  }

  send(lines) {
    if (!lines) return;
    if (this.node) {
      this.node.port.postMessage(lines);
      return;
    }
    for (const l of lines.split("\n")) {
      if (l && !l.startsWith("sfx ")) this.queue.push(l + "\n");
    }
    if (this.queue.length > 64) this.queue.splice(0, this.queue.length - 64);
  }

  suspend() {
    if (this.ctx) this.ctx.suspend();
  }

  resume() {
    if (this.ctx) this.ctx.resume();
  }
}
