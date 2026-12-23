(() => {
  'use strict'

  const $ = (id) => document.getElementById(id)
  const STEP = 1 / 60
  const MAX_STEPS = 4
  const P = (globalThis.__playset = {
    state: 'loading', backend: '', adapter: '', audio: '', t: {}, frames: 0, steps: 0,
    stepMs: 0, renderMs: 0, frameDt: [], errors: [], firstFrameMs: 0, wasmBytes: 0, audioPeak: 0, audioActive: 0
  })
  const params = new URLSearchParams((location.hash || '').slice(1) || (location.search || '').slice(1))
  const meta = readJson('ps-meta') || {}
  let canvas = $('view')
  let rt = null
  let game = { name: 'game.js', src: '' }
  let running = null
  let scriptError = null
  let dead = false
  let paused = false
  let raf = 0
  let last = 0
  let acc = 0
  let controls = null
  let tick = null
  let seed = 1

  const mark = (k) => { P.t[k] = Math.round(performance.now()) }
  const progress = (f, text) => {
    $('progress').style.width = (Math.max(0, Math.min(1, f)) * 100).toFixed(1) + '%'
    if (text) $('stage-text').textContent = text
  }

  function readJson(id) {
    const el = $(id)
    const t = el && el.textContent.trim()
    if (!t) return null
    try { return JSON.parse(t) } catch (e) { return null }
  }

  function message(e) {
    if (e && typeof e === 'object' && 'message' in e) return String(e.message)
    return String(e)
  }

  function clean(m) {
    return String(m).replace(/^Uncaught /, '').replace(/Failed to execute '[^']*' on '[^']*': /, '')
  }

  const WRAP_HEAD = '(function () {'

  function unwrapCol(file, line, col) {
    return file === game.name && line === 1 && col > WRAP_HEAD.length ? col - WRAP_HEAD.length : col
  }

  function locate(e, file) {
    const re = new RegExp(file.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + ':(\\d+):(\\d+)')
    const m = String((e && e.stack) || '').match(re)
    return m ? [Number(m[1]), unwrapCol(file, Number(m[1]), Number(m[2]))] : [0, 0]
  }

  function showError(kind, msg, file, line, col) {
    if (dead) return
    dead = true
    P.state = 'error'
    P.errors.push({ kind, message: msg, file: file || '', line: line || 0, col: col || 0 })
    cancelAnimationFrame(raf)
    if (document.pointerLockElement) document.exitPointerLock()
    $('loader').classList.add('gone')
    $('title-card').hidden = true
    $('paused').hidden = true
    $('err-kind').textContent = kind
    $('err-msg').textContent = msg
    const where = file && line ? file + ', line ' + line + (col ? ', column ' + col : '') : file || ''
    $('err-where').textContent = where
    const pre = $('err-code')
    pre.textContent = ''
    if (file === game.name && line && game.src) {
      const lines = game.src.split('\n')
      for (let n = Math.max(1, line - 3); n <= Math.min(lines.length, line + 2); n++) {
        const d = document.createElement('div')
        if (n === line) d.className = 'hit'
        const i = document.createElement('i')
        i.textContent = n
        d.appendChild(i)
        d.appendChild(document.createTextNode(lines[n - 1] || ' '))
        pre.appendChild(d)
      }
      pre.hidden = false
    }
    $('error').hidden = false
    console.error(kind + ': ' + msg + (where ? ' (' + where + ')' : ''))
  }

  globalThis.__playsetPanic = (msg) => {
    const [text, at] = String(msg).split('\n')
    showError('Engine error', text, at ? 'in the engine at ' + at : '', 0, 0)
  }

  addEventListener('error', (e) => {
    if (running) {
      scriptError = { msg: clean(e.message || message(e.error)), line: e.lineno, col: unwrapCol(running, e.lineno, e.colno) }
      e.preventDefault()
      return
    }
    if (dead) return
    const [l, c] = e.error ? locate(e.error, game.name) : [0, 0]
    showError(l ? 'Script error' : 'Error', clean(e.message || message(e.error)), l ? game.name : '', l, c)
  })
  addEventListener('unhandledrejection', (e) => {
    const [l, c] = locate(e.reason, game.name)
    showError(l ? 'Script error' : 'Error', message(e.reason), l ? game.name : '', l, c)
  })

  function runScript(name, src, wrap) {
    running = name
    scriptError = null
    const s = document.createElement('script')
    s.textContent = (wrap ? WRAP_HEAD + src + '\n})()' : src) + '\n//# sourceURL=' + name
    document.head.appendChild(s)
    s.remove()
    running = null
    if (scriptError) {
      const err = scriptError
      scriptError = null
      throw Object.assign(new Error(err.msg), { psLine: err.line, psCol: err.col, psFile: name })
    }
  }

  function b64bytes(s) {
    s = s.replace(/\s+/g, '')
    if (Uint8Array.fromBase64) return Uint8Array.fromBase64(s)
    const bin = atob(s)
    const out = new Uint8Array(bin.length)
    for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i)
    return out
  }

  async function unpack(el) {
    const codec = el.dataset.codec || 'deflate-raw'
    const size = Number(el.dataset.size || 0)
    const packed = b64bytes(el.textContent)
    el.textContent = ''
    if (codec === 'none') return packed
    if (!('DecompressionStream' in globalThis)) throw new Error('This browser cannot unpack the game (no DecompressionStream). Open it in a current Chrome, Edge, Firefox or Safari.')
    const reader = new Blob([packed]).stream().pipeThrough(new DecompressionStream(codec)).getReader()
    const parts = []
    let got = 0
    for (;;) {
      const { done, value } = await reader.read()
      if (done) break
      parts.push(value)
      got += value.length
      if (size) progress(0.04 + 0.56 * got / size, 'Unpacking engine \u00b7 ' + (got / 1048576).toFixed(1) + ' MB')
    }
    const out = new Uint8Array(got)
    let o = 0
    for (const p of parts) { out.set(p, o); o += p.length }
    return out
  }

  function fit() {
    const dpr = Math.min(globalThis.devicePixelRatio || 1, 2)
    let w = Math.max(1, Math.round(canvas.clientWidth * dpr))
    let h = Math.max(1, Math.round(canvas.clientHeight * dpr))
    const budget = Number(params.get('pixels')) || 2.4e6
    const s = Math.min(1, Math.sqrt(budget / (w * h)))
    w = Math.max(1, Math.round(w * s))
    h = Math.max(1, Math.round(h * s))
    if (canvas.width !== w || canvas.height !== h) {
      canvas.width = w
      canvas.height = h
      if (rt) rt.resize(w, h)
    }
  }

  async function detectGpu(prefer) {
    if (prefer === 'webgl2' || !navigator.gpu) return 'webgl2'
    for (let i = 0; i < 3; i++) {
      try {
        const a = await navigator.gpu.requestAdapter({ powerPreference: 'high-performance' })
        if (a) {
          const info = a.info || {}
          P.gpuInfo = [info.vendor, info.architecture, info.description].filter(Boolean).join(' ')
          return 'webgpu'
        }
      } catch (e) {}
      await new Promise((r) => setTimeout(r, 120 * (i + 1)))
    }
    return 'webgl2'
  }

  async function createRuntime(prefer, seed) {
    fit()
    prefer = await detectGpu(prefer)
    try {
      return await wasm_bindgen.Runtime.create(canvas, prefer, seed)
    } catch (e) {
      if (prefer === 'webgl2') throw new Error('This browser has neither WebGPU nor WebGL2 turned on, so the game cannot draw. Try a current Chrome, Edge, Firefox or Safari with hardware acceleration enabled. (' + message(e) + ')')
      console.warn('playset: WebGPU start failed, falling back to WebGL2: ' + message(e))
      const fresh = canvas.cloneNode(false)
      canvas.replaceWith(fresh)
      canvas = fresh
      fit()
      return await wasm_bindgen.Runtime.create(canvas, 'webgl2', seed)
    }
  }

  function bindOps() {
    const names = JSON.parse(wasm_bindgen.Runtime.op_names())
    const call = (id, ...a) => {
      const r = rt.op(id, JSON.stringify(a))
      return r === '' ? undefined : JSON.parse(r)
    }
    const ops = {}
    names.forEach((n, i) => { ops[n] = (...a) => call(i, ...a) })
    globalThis.__ops = ops
    globalThis.__ps = call
    globalThis.__ps_ops = names
    globalThis.__ps_host = 'web'
  }

  function flushLogs() {
    const t = rt.take_logs()
    if (t) for (const line of t.split('\n')) console.log('[game] ' + line)
  }

  const KEY_LABEL = { move: ['WASD', 'arrows'], jump: ['Space'], fire: ['Click', 'F'], action: ['E'], alt: ['Shift'], pointer: ['Mouse'] }
  const PAD_ORDER = ['move', 'jump', 'fire', 'action', 'alt', 'pointer']
  const PAD_LABEL = { move: ['L stick'], jump: ['A'], fire: ['X', 'RT'], action: ['B'], alt: ['LB', 'RB'], pointer: ['Mouse'] }
  const KART_PAD_LABEL = { move: ['RT', 'LT', 'L stick'], jump: ['A'], fire: ['X'], action: ['B'], alt: ['RB'] }
  let padMode = false
  const coarse = !!(globalThis.matchMedia && matchMedia('(pointer: coarse)').matches)
  const embedded = (() => { try { return window.self !== window.top } catch (e) { return true } })()

  function showHints() {
    for (const id of ['title-hint', 'play-hint']) {
      const el = $(id)
      if (!el) continue
      el.textContent = ''
      el.appendChild(hintHtml(controls, padMode))
    }
  }

  addEventListener('gamepadconnected', () => {
    if (padMode || !controls) return
    padMode = true
    showHints()
  })

  function readControls() {
    let c = null
    try { c = rt.controls() ? JSON.parse(rt.controls()) : null } catch (e) { c = null }
    if (!c || typeof c !== 'object') c = meta.controls || null
    if (!c || typeof c !== 'object') c = { move: 'move', jump: 'jump' }
    return c
  }

  const pointerGame = () => !!(controls && controls.kind === 'pointer')

  function touchHint(c) {
    const frag = document.createDocumentFragment()
    if (c.kind === 'pointer') {
      const span = document.createElement('span')
      const kb = document.createElement('kbd')
      kb.textContent = 'Tap'
      span.appendChild(kb)
      span.appendChild(document.createTextNode(' to play'))
      frag.appendChild(span)
      return frag
    }
    if (c.move) {
      const span = document.createElement('span')
      const kb = document.createElement('kbd')
      kb.textContent = 'Drag left side'
      span.appendChild(kb)
      span.appendChild(document.createTextNode(' ' + c.move))
      frag.appendChild(span)
    }
    const names = ['jump', 'fire', 'action', 'alt'].filter((k) => c[k])
    if (names.length) {
      const span = document.createElement('span')
      names.forEach((k) => {
        const kb = document.createElement('kbd')
        kb.className = 'tap'
        kb.textContent = c[k]
        span.appendChild(kb)
      })
      span.appendChild(document.createTextNode(' buttons'))
      frag.appendChild(span)
    }
    return frag
  }

  function customHint(parts) {
    const frag = document.createDocumentFragment()
    for (const [keys, label] of parts) {
      const span = document.createElement('span')
      String(keys).split('/').forEach((key, i) => {
        if (i) span.appendChild(document.createTextNode('/'))
        const kb = document.createElement('kbd')
        kb.textContent = key
        span.appendChild(kb)
      })
      if (label) span.appendChild(document.createTextNode(' ' + label))
      frag.appendChild(span)
    }
    return frag
  }

  function hintHtml(c, pad) {
    if (coarse && !pad && (c.move || c.kind === 'pointer')) return touchHint(c)
    if (Array.isArray(c.custom) && c.custom.length && !pad) return customHint(c.custom)
    const frag = document.createDocumentFragment()
    for (const k of PAD_ORDER) {
      if (!c[k]) continue
      const span = document.createElement('span')
      const keys = (pad ? (c.kind === 'kart' ? KART_PAD_LABEL : PAD_LABEL) : KEY_LABEL)[k]
      keys.forEach((key, i) => {
        if (i) span.appendChild(document.createTextNode('/'))
        const kb = document.createElement('kbd')
        kb.textContent = key
        span.appendChild(kb)
      })
      span.appendChild(document.createTextNode(' ' + c[k]))
      frag.appendChild(span)
    }
    if (c.look === 'mouse' && !pad) {
      const span = document.createElement('span')
      const kb = document.createElement('kbd')
      kb.textContent = 'Mouse'
      span.appendChild(kb)
      span.appendChild(document.createTextNode(' look'))
      frag.appendChild(span)
    }
    return frag
  }

  const down = new Set()
  const held = new Map()
  const fresh = new Set()
  const latch = (k) => { held.set(k, performance.now() + 50); fresh.add(k) }
  const tapped = (k) => fresh.has(k) || (held.get(k) || 0) > performance.now()
  const axes = new Float32Array(14)
  const mouse = { x: 0.5, y: 0.5, px: 0.5, py: 0.5, valid: false, left: false, right: false }
  const touch = { on: false, id: -1, ox: 0, oy: 0, x: 0, y: 0, btn: new Set() }
  const GAME_KEYS = new Set(['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Space', 'Tab'])

  const HINT_MAX_MS = 6000
  const HINT_AFTER_INPUT_MS = 1500
  let hintFade = 0
  let hintInput = false
  function fadeHint() {
    clearTimeout(hintFade)
    $('hud-hint').classList.add('fade')
  }
  function hintSawInput() {
    if (hintInput || P.state !== 'playing') return
    hintInput = true
    clearTimeout(hintFade)
    hintFade = setTimeout(fadeHint, HINT_AFTER_INPUT_MS)
  }
  let hintLift = -1
  function liftHint() {
    const hint = $('hud-hint')
    if (hint.hidden || hint.classList.contains('fade')) return
    let band = 0
    try { band = rt.hud_bottom() } catch (e) { band = 0 }
    const k = canvas.clientHeight > 0 ? canvas.clientHeight / Math.max(1, canvas.height) : 1
    const lift = band > 0 ? Math.round(22 + band * k + 10) : 22
    if (lift !== hintLift) {
      hintLift = lift
      hint.style.bottom = lift + 'px'
    }
  }

  addEventListener('keydown', (e) => {
    if (P.state === 'title' && (e.code === 'Enter' || e.code === 'Space')) { e.preventDefault(); play(); return }
    if (P.state !== 'playing') return
    hintSawInput()
    if (GAME_KEYS.has(e.code)) e.preventDefault()
    if (e.code === 'KeyM' && !e.repeat) toggleMute()
    down.add(e.code)
    if (!e.repeat) latch(e.code)
  })
  addEventListener('keyup', (e) => { down.delete(e.code) })
  addEventListener('blur', () => {
    down.clear()
    mouse.left = mouse.right = false
    touch.btn.clear()
    if (embedded && !touch.on && P.state === 'playing') setPaused(true, 'Click to play')
  })

  function pointerPos(e) {
    const r = canvas.getBoundingClientRect()
    mouse.x = Math.min(1, Math.max(0, (e.clientX - r.left) / r.width))
    mouse.y = Math.min(1, Math.max(0, (e.clientY - r.top) / r.height))
    mouse.valid = true
  }
  addEventListener('pointermove', (e) => {
    if (e.pointerType === 'touch' || document.pointerLockElement === canvas) return
    pointerPos(e)
  })
  canvas.addEventListener('pointerdown', (e) => {
    if (e.pointerType === 'touch' && !pointerGame()) return
    canvas.focus()
    pointerPos(e)
    if (P.state === 'playing') hintSawInput()
    if (e.button === 0) { mouse.left = true; mouse.px = mouse.x; mouse.py = mouse.y; latch('mouse0') }
    if (e.button === 2) { mouse.right = true; latch('mouse2') }
    if (controls && controls.look === 'mouse' && document.pointerLockElement !== canvas && canvas.requestPointerLock) {
      try { canvas.requestPointerLock() } catch (err) {}
    }
  })
  addEventListener('pointerup', (e) => {
    if (e.pointerType === 'touch' && !pointerGame()) return
    if (e.button === 0) mouse.left = false
    if (e.button === 2) mouse.right = false
  })
  canvas.addEventListener('contextmenu', (e) => e.preventDefault())

  function keyName(code) {
    if (code.startsWith('Key')) return code.slice(3).toLowerCase()
    if (code.startsWith('Digit')) return code.slice(5)
    if (code.startsWith('Numpad')) return 'numpad' + code.slice(6).toLowerCase()
    if (code.startsWith('Shift')) return 'shift'
    if (code.startsWith('Control')) return 'ctrl'
    if (code.startsWith('Alt')) return 'alt'
    if (code.startsWith('Meta')) return 'meta'
    return code.toLowerCase()
  }

  function dead0(v, z) { return Math.abs(v) < z ? 0 : (v - Math.sign(v) * z) / (1 - z) }

  function pollInput() {
    const k = (c) => (down.has(c) || tapped(c) ? 1 : 0)
    let mx = Math.max(k('KeyD'), k('ArrowRight')) - Math.max(k('KeyA'), k('ArrowLeft'))
    let my = Math.max(k('KeyW'), k('ArrowUp')) - Math.max(k('KeyS'), k('ArrowDown'))
    let ax = 0, ay = 0, aimOn = false
    let jump = !!k('Space'), fire = !!k('KeyF') || mouse.left || tapped('mouse0'), action = !!k('KeyE')
    let alt = !!k('ShiftLeft') || !!k('ShiftRight') || mouse.right || tapped('mouse2')
    let pause = down.has('Escape') || down.has('KeyP')
    const pads = navigator.getGamepads ? navigator.getGamepads() : []
    for (const gp of pads) {
      if (!gp || !gp.connected) continue
      const b = (i) => !!(gp.buttons[i] && (gp.buttons[i].pressed || gp.buttons[i].value > 0.5))
      const val = (i) => (gp.buttons[i] ? +gp.buttons[i].value || (gp.buttons[i].pressed ? 1 : 0) : 0)
      const kart = controls && controls.kind === 'kart'
      const lx = dead0(gp.axes[0] || 0, 0.15), ly = dead0(gp.axes[1] || 0, 0.15)
      const rx = dead0(gp.axes[2] || 0, 0.15), ry = dead0(gp.axes[3] || 0, 0.15)
      if (Math.abs(lx) + Math.abs(ly) > Math.abs(mx) + Math.abs(my)) { mx = lx; my = -ly }
      if (kart) {
        const throttle = val(7) - val(6)
        if (Math.abs(throttle) > 0.05 && Math.abs(throttle) > Math.abs(my)) my = throttle
        jump = jump || b(0)
        action = action || b(1)
        fire = fire || b(2)
        alt = alt || b(3) || b(4) || b(5)
        pause = pause || b(9)
        if (b(14)) mx = -1
        if (b(15)) mx = 1
        continue
      }
      if (b(14)) mx = -1
      if (b(15)) mx = 1
      if (b(12)) my = 1
      if (b(13)) my = -1
      if (rx || ry) { ax = rx; ay = -ry; aimOn = true }
      jump = jump || b(0)
      action = action || b(1)
      fire = fire || b(2) || b(7)
      alt = alt || b(3) || b(4) || b(5) || b(6)
      pause = pause || b(9)
    }
    if (touch.on) {
      if (touch.id >= 0) {
        const dx = (touch.x - touch.ox) / 56, dy = (touch.y - touch.oy) / 56
        const l = Math.hypot(dx, dy)
        const s = l > 1 ? 1 / l : 1
        mx = dx * s
        my = -dy * s
      }
      const tb = (n) => touch.btn.has(n) || tapped('touch-' + n)
      jump = jump || tb('jump')
      fire = fire || tb('fire')
      action = action || tb('action')
      alt = alt || tb('alt')
    }
    axes[0] = mx; axes[1] = my; axes[2] = ax; axes[3] = ay; axes[4] = aimOn ? 1 : 0
    axes[5] = jump ? 1 : 0; axes[6] = fire ? 1 : 0; axes[7] = action ? 1 : 0; axes[8] = alt ? 1 : 0; axes[9] = pause ? 1 : 0
    const press = fresh.has('mouse0')
    axes[10] = mouse.valid ? 1 : 0; axes[11] = press ? mouse.px : mouse.x; axes[12] = press ? mouse.py : mouse.y; axes[13] = mouse.left || tapped('mouse0') ? 1 : 0
    let keys = ''
    for (const c of down) keys += (keys ? ' ' : '') + keyName(c)
    rt.set_input(axes, keys)
    fresh.clear()
  }

  function setupTouch(c) {
    const root = $('touch')
    const zone = root.querySelector('.zone')
    const stick = root.querySelector('.stick')
    const knob = root.querySelector('.knob')
    const btns = root.querySelector('.btns')
    btns.textContent = ''
    const order = [['alt', ''], ['action', ''], ['fire', ''], ['jump', 'big']]
    for (const [k, cls] of order) {
      if (!c[k]) continue
      const b = document.createElement('button')
      b.type = 'button'
      b.textContent = c[k]
      if (cls) b.className = cls
      const on = (e) => { e.preventDefault(); touch.btn.add(k); latch('touch-' + k); b.classList.add('down') }
      const off = (e) => { e.preventDefault(); touch.btn.delete(k); b.classList.remove('down') }
      b.addEventListener('pointerdown', on)
      b.addEventListener('pointerup', off)
      b.addEventListener('pointercancel', off)
      b.addEventListener('pointerleave', off)
      btns.appendChild(b)
    }
    stick.classList.add('ghost')
    stick.style.left = Math.round(innerWidth * 0.18) + 'px'
    stick.style.top = Math.round(innerHeight * 0.68) + 'px'
    zone.addEventListener('pointerdown', (e) => {
      if (touch.id >= 0) return
      stick.classList.remove('ghost')
      touch.id = e.pointerId
      touch.ox = touch.x = e.clientX
      touch.oy = touch.y = e.clientY
      stick.style.left = e.clientX + 'px'
      stick.style.top = e.clientY + 'px'
      knob.style.transform = ''
      stick.classList.add('on')
      zone.setPointerCapture(e.pointerId)
    })
    zone.addEventListener('pointermove', (e) => {
      if (e.pointerId !== touch.id) return
      touch.x = e.clientX
      touch.y = e.clientY
      let dx = touch.x - touch.ox, dy = touch.y - touch.oy
      const l = Math.hypot(dx, dy)
      if (l > 56) { dx *= 56 / l; dy *= 56 / l }
      knob.style.transform = 'translate(' + dx + 'px,' + dy + 'px)'
    })
    const end = (e) => {
      if (e.pointerId !== touch.id) return
      touch.id = -1
      stick.classList.remove('on')
    }
    zone.addEventListener('pointerup', end)
    zone.addEventListener('pointercancel', end)
  }

  function enableTouch() {
    if (touch.on || P.state !== 'playing') return
    touch.on = true
    $('corner').classList.add('touch')
    $('corner').classList.remove('idle')
    setupTouch(controls || {})
    $('touch').hidden = false
    $('hud-hint').hidden = true
  }
  addEventListener('pointerdown', (e) => { if (e.pointerType === 'touch' && !pointerGame()) enableTouch() }, true)

  const audio = { ctx: null, node: null, gain: null, mode: '', sent: 0, played: 0, muted: false }

  function startAudio() {
    const AC = globalThis.AudioContext || globalThis.webkitAudioContext
    if (!AC || audio.ctx) return
    let ctx
    try { ctx = new AC({ latencyHint: 'interactive' }) } catch (e) { return }
    audio.ctx = ctx
    audio.gain = ctx.createGain()
    audio.gain.connect(ctx.destination)
    rt.start_audio(ctx.sampleRate)
    const fallback = () => {
      const node = ctx.createScriptProcessor(1024, 0, 2)
      node.onaudioprocess = (e) => {
        const out = e.outputBuffer
        const L = out.getChannelData(0), R = out.getChannelData(1)
        if (dead || paused || !rt) { L.fill(0); R.fill(0); return }
        const buf = rt.audio(out.length)
        meter(buf)
        for (let i = 0, j = 0; i < out.length; i++, j += 2) { L[i] = buf[j]; R[i] = buf[j + 1] }
      }
      node.connect(audio.gain)
      audio.node = node
      audio.mode = P.audio = 'scriptprocessor'
    }
    ctx.resume()
    const src = ($('ps-worklet') || {}).textContent || ''
    if (!ctx.audioWorklet || !src.trim() || typeof AudioWorkletNode === 'undefined') { fallback(); return }
    const urls = ['data:text/javascript;base64,' + btoa(src), URL.createObjectURL(new Blob([src], { type: 'text/javascript' }))]
    const load = (i) => ctx.audioWorklet.addModule(urls[i]).catch((e) => (i + 1 < urls.length ? load(i + 1) : Promise.reject(e)))
    load(0).then(() => {
      const node = new AudioWorkletNode(ctx, 'playset-out', { numberOfInputs: 0, numberOfOutputs: 1, outputChannelCount: [2] })
      node.port.onmessage = (e) => { audio.played = e.data; pumpAudio() }
      node.connect(audio.gain)
      audio.node = node
      audio.mode = P.audio = 'worklet'
      pumpAudio()
    }).catch((e) => {
      console.warn('playset: AudioWorklet unavailable (' + message(e) + '), using ScriptProcessor')
      fallback()
    })
  }

  function meter(buf) {
    let peak = 0
    for (let i = 0; i < buf.length; i += 4) { const v = Math.abs(buf[i]); if (v > peak) peak = v }
    if (peak > P.audioPeak) P.audioPeak = peak
    if (peak > 0.001) P.audioActive += buf.length / 2 / (audio.ctx ? audio.ctx.sampleRate : 48000)
  }

  function pumpAudio() {
    if (audio.mode !== 'worklet' || dead || paused || !rt) return
    const target = Math.round(audio.ctx.sampleRate * 0.06)
    let ahead = audio.sent - audio.played
    if (ahead < 0) { audio.sent = audio.played; ahead = 0 }
    if (ahead >= target) return
    const n = Math.ceil((target - ahead) / 128) * 128
    const buf = rt.audio(n)
    meter(buf)
    audio.node.port.postMessage(buf, [buf.buffer])
    audio.sent += n
  }

  function toggleMute() {
    audio.muted = !audio.muted
    if (audio.gain) audio.gain.gain.value = audio.muted ? 0 : 1
    $('wave').style.opacity = audio.muted ? '0.15' : '1'
  }

  function setPaused(on, label) {
    if (dead || P.state !== 'playing' || paused === on) return
    paused = on
    $('paused').hidden = !on
    if (label) $('paused-label').textContent = label
    if (audio.ctx) on ? audio.ctx.suspend() : audio.ctx.resume()
    if (!on) { last = performance.now(); acc = 0 }
    down.clear()
  }

  document.addEventListener('visibilitychange', () => { if (document.hidden) setPaused(true, 'Click to resume') })
  document.addEventListener('pointerlockchange', () => {
    if (document.pointerLockElement !== canvas && controls && controls.look === 'mouse' && P.state === 'playing') setPaused(true, 'Click to resume')
  })
  $('paused').addEventListener('click', () => {
    setPaused(false)
    if (controls && controls.look === 'mouse' && canvas.requestPointerLock) { try { canvas.requestPointerLock() } catch (e) {} }
  })

  function stepOnce() {
    pollInput()
    try {
      if (tick) tick(STEP)
      else rt.step_without_script()
    } catch (e) {
      const [l, c] = locate(e, game.name)
      showError(l ? 'Script error' : 'Engine error', message(e), l ? game.name : '', l, c)
      return false
    }
    rt.drain_audio()
    flushLogs()
    P.steps++
    if (rt.restart_requested()) return restart()
    return true
  }

  function loadGame() {
    try {
      runScript('prelude.js', wasm_bindgen.Runtime.prelude())
    } catch (e) {
      showError('Engine error', 'prelude.js: ' + e.message, 'prelude.js', e.psLine, e.psCol)
      return false
    }
    try {
      runScript(game.name, game.src, true)
    } catch (e) {
      showError('Script error', e.message, game.name, e.psLine, e.psCol)
      return false
    }
    tick = typeof globalThis.__playsetTick === 'function' ? globalThis.__playsetTick : null
    rt.finish_load()
    rt.drain_audio()
    flushLogs()
    return true
  }

  function restart() {
    P.restarts = (P.restarts || 0) + 1
    rt.reset(seed)
    return loadGame()
  }

  function loop(now) {
    if (dead) return
    raf = requestAnimationFrame(loop)
    let dt = (now - last) / 1000
    last = now
    if (P.frameDt.length >= 1200) P.frameDt.shift()
    P.frameDt.push(dt * 1000)
    if (dt > 0.25) dt = 0.25
    if (!paused) {
      acc += dt
      let n = 0
      const t0 = performance.now()
      while (acc >= STEP && n < MAX_STEPS) {
        if (!stepOnce()) return
        acc -= STEP
        n++
      }
      if (n === MAX_STEPS && acc > STEP) acc = STEP
      if (n) P.stepMs = P.stepMs * 0.95 + ((performance.now() - t0) / n) * 0.05
    }
    fit()
    const t1 = performance.now()
    rt.render()
    P.renderMs = P.renderMs * 0.95 + (performance.now() - t1) * 0.05
    if (P.grab) {
      P.grab = false
      try { P.grabbed = canvas.toDataURL(P.grabType || 'image/png', 0.86) } catch (e) { P.grabbed = 'error: ' + message(e) }
    }
    P.frames++
    if ((P.frames & 15) === 0) P.gameState = rt.state()
    if ((P.frames & 7) === 0) liftHint()
    pumpAudio()
  }

  function play() {
    if (P.state !== 'title' || dead) return
    P.state = 'playing'
    mark('play')
    $('title-card').classList.remove('on')
    setTimeout(() => { $('title-card').hidden = true }, 350)
    $('corner').hidden = false
    const hint = $('hud-hint')
    hint.hidden = !$('play-hint').childNodes.length || touch.on
    hintFade = setTimeout(fadeHint, HINT_MAX_MS)
    startAudio()
    if (controls && controls.look === 'mouse' && canvas.requestPointerLock) { try { canvas.requestPointerLock() } catch (e) {} }
    canvas.focus()
    if (coarse && pointerGame()) $('corner').classList.add('touch')
    else if (coarse) enableTouch()
    else armIdle()
    last = performance.now()
    acc = 0
    raf = requestAnimationFrame(loop)
  }

  let idleTimer = 0
  function armIdle() {
    $('corner').classList.remove('idle')
    clearTimeout(idleTimer)
    idleTimer = setTimeout(() => { if (P.state === 'playing' && !touch.on) $('corner').classList.add('idle') }, 2500)
  }
  addEventListener('pointermove', (e) => { if (e.pointerType !== 'touch' && P.state === 'playing') armIdle() }, { passive: true })

  $('title-card').addEventListener('click', play)
  $('b-mute').addEventListener('click', toggleMute)
  $('b-full').addEventListener('click', () => {
    if (document.fullscreenElement) document.exitFullscreen()
    else if (document.documentElement.requestFullscreen) document.documentElement.requestFullscreen().catch(() => {})
  })
  if (!document.documentElement.requestFullscreen || document.fullscreenEnabled === false) $('b-full').hidden = true
  $('err-reload').addEventListener('click', () => location.reload())
  $('err-copy').addEventListener('click', () => {
    const t = $('err-kind').textContent + ': ' + $('err-msg').textContent + '\n' + $('err-where').textContent
    if (navigator.clipboard) navigator.clipboard.writeText(t).catch(() => {})
  })
  new ResizeObserver(() => { if (rt && P.state !== 'playing') { fit(); rt.render() } }).observe(canvas)

  async function boot() {
    mark('start')
    progress(0.02, 'Unpacking engine')
    const wasmEl = $('ps-wasm')
    if (!wasmEl || !wasmEl.textContent.trim()) throw new Error('This page has no engine inside. Export it again with `playset export`.')
    const bytes = await unpack(wasmEl)
    P.wasmBytes = bytes.length
    mark('unpacked')
    progress(0.62, 'Compiling engine')
    const module = await WebAssembly.compile(bytes)
    await wasm_bindgen({ module_or_path: module })
    mark('compiled')
    progress(0.8, 'Starting graphics')
    const prefer = params.get('backend') || meta.backend || 'auto'
    seed = Number(params.get('seed') || meta.seed || 1)
    rt = await createRuntime(prefer, seed)
    P.backend = rt.backend()
    P.adapter = P.backend === 'webgpu' && P.gpuInfo ? P.gpuInfo + ' ' + rt.adapter() : rt.adapter()
    mark('gpu')
    progress(0.94, 'Building the world')
    bindOps()
    const g = readJson('ps-game')
    if (g && typeof g === 'object') game = { name: g.name || 'game.js', src: String(g.source || '') }
    if (!loadGame()) return
    mark('script')
    const title = rt.title() || meta.title || 'Untitled game'
    document.title = title
    $('game-title').textContent = title
    controls = readControls()
    showHints()
    if (coarse) $('play-label').textContent = 'Tap to play'
    fit()
    rt.render()
    requestAnimationFrame(() => {
      mark('first_frame')
      P.firstFrameMs = P.t.first_frame
      progress(1, '')
      $('loader').classList.add('gone')
      $('title-card').hidden = false
      requestAnimationFrame(() => $('title-card').classList.add('on'))
      P.state = 'title'
      if (params.get('autoplay') === '1') play()
    })
  }

  boot().catch((e) => {
    const [l, c] = locate(e, game.name)
    showError(l ? 'Script error' : 'Could not start', message(e), l ? game.name : '', l, c)
  })
})()
