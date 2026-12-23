'use strict'

const fs = require('fs')
const path = require('path')
const http = require('http')
const { execFileSync } = require('child_process')
const { chromium } = require('playwright')

const PROFILES = {
  'linux-vulkan': ['--enable-unsafe-webgpu', '--enable-features=Vulkan,VulkanFromANGLE,DefaultANGLEVulkan', '--use-vulkan=native', '--use-angle=vulkan', '--ignore-gpu-blocklist', '--disable-vulkan-surface', '--disable-gpu-sandbox'],
  'linux-vulkan-uncapped': ['--enable-unsafe-webgpu', '--enable-features=Vulkan,VulkanFromANGLE,DefaultANGLEVulkan', '--use-vulkan=native', '--use-angle=vulkan', '--ignore-gpu-blocklist', '--disable-vulkan-surface', '--disable-gpu-sandbox', '--disable-gpu-vsync', '--disable-frame-rate-limit'],
  'mac-uncapped': ['--enable-unsafe-webgpu', '--ignore-gpu-blocklist', '--disable-gpu-vsync', '--disable-frame-rate-limit'],
  'linux-vulkan-surface': ['--enable-unsafe-webgpu', '--enable-features=Vulkan,VulkanFromANGLE,DefaultANGLEVulkan', '--use-vulkan=native', '--use-angle=vulkan', '--ignore-gpu-blocklist', '--disable-gpu-sandbox'],
  'linux-swiftshader-webgpu': ['--enable-unsafe-webgpu', '--use-webgpu-adapter=swiftshader', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'],
  'linux-swiftshader': ['--enable-unsafe-webgpu', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'],
  mac: ['--enable-unsafe-webgpu', '--ignore-gpu-blocklist'],
  plain: []
}

function parseArgs(argv) {
  const o = { pages: [], out: 'box-out/harness', seconds: 10, backends: ['webgpu', 'webgl2'], profile: process.platform === 'darwin' ? 'mac' : 'linux-vulkan', http: false, covers: null, playset: null, keys: true, width: 1280, height: 720, label: '', mobile: false, gamepad: false, embed: null }
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i]
    const v = () => argv[++i]
    if (a === '--out') o.out = v()
    else if (a === '--seconds') o.seconds = Number(v())
    else if (a === '--backends') o.backends = v().split(',')
    else if (a === '--profile') o.profile = v()
    else if (a === '--http') o.http = true
    else if (a === '--covers') o.covers = v()
    else if (a === '--playset') o.playset = v()
    else if (a === '--no-keys') o.keys = false
    else if (a === '--gamepad') o.gamepad = true
    else if (a === '--embed') { const [w, h] = v().split('x').map(Number); o.embed = { w, h } }
    else if (a === '--size') { const [w, h] = v().split('x').map(Number); o.width = w; o.height = h }
    else if (a === '--label') o.label = v()
    else if (a === '--mobile') { o.mobile = true; o.width = 844; o.height = 390; o.keys = false }
    else o.pages.push(a)
  }
  return o
}

function serve(root) {
  const types = { '.html': 'text/html; charset=utf-8', '.png': 'image/png', '.js': 'text/javascript', '.json': 'application/json', '.jpg': 'image/jpeg', '.webp': 'image/webp' }
  const server = http.createServer((req, res) => {
    let p = decodeURIComponent(req.url.split('?')[0])
    if (p.endsWith('/')) p += 'index.html'
    const f = path.join(root, path.normalize(p).replace(/^(\.\.[/\\])+/, ''))
    fs.readFile(f, (err, data) => {
      if (err) { res.writeHead(404); res.end('not found'); return }
      res.writeHead(200, { 'content-type': types[path.extname(f)] || 'application/octet-stream' })
      res.end(data)
    })
  })
  return new Promise((resolve) => server.listen(0, '127.0.0.1', () => resolve(server)))
}

function stats(list) {
  if (!list.length) return { p50: 0, p95: 0, max: 0 }
  const s = [...list].sort((a, b) => a - b)
  const q = (f) => s[Math.min(s.length - 1, Math.floor(f * s.length))]
  return { p50: +q(0.5).toFixed(2), p95: +q(0.95).toFixed(2), max: +s[s.length - 1].toFixed(2) }
}

async function runOne(browser, url, name, backend, o) {
  const context = await browser.newContext(o.mobile ? { viewport: { width: o.width, height: o.height }, deviceScaleFactor: 2, hasTouch: true, isMobile: true } : { viewport: { width: o.width, height: o.height }, deviceScaleFactor: 1 })
  if (backend === 'webgl2') {
    await context.addInitScript(() => {
      try { Object.defineProperty(Navigator.prototype, 'gpu', { get: () => undefined, configurable: true }) } catch (e) {}
      try { Object.defineProperty(navigator, 'gpu', { get: () => undefined, configurable: true }) } catch (e) {}
    })
  }
  if (o.gamepad) {
    await context.addInitScript(() => {
      const pad = { id: 'Harness pad (STANDARD GAMEPAD)', index: 0, connected: true, mapping: 'standard', timestamp: 0, axes: [0, 0, 0, 0], buttons: Array.from({ length: 17 }, () => ({ pressed: false, touched: false, value: 0 })) }
      globalThis.__fakePad = pad
      navigator.getGamepads = () => [pad, null, null, null]
    })
  }
  const page = await context.newPage()
  let ctx = page
  const gameLog = []
  const consoleErrors = []
  const consoleWarnings = []
  const pageErrors = []
  page.on('console', (m) => {
    if (m.type() === 'error') consoleErrors.push(m.text())
    if (m.type() === 'warning') consoleWarnings.push(m.text())
    if (m.type() === 'log' && m.text().startsWith('[game] ')) gameLog.push(m.text().slice(7))
  })
  page.on('pageerror', (e) => pageErrors.push(String(e && e.message || e)))
  const tag = (o.label ? o.label + '-' : '') + name + '-' + backend + (o.mobile ? '-mobile' : '') + (o.embed ? '-embed' + o.embed.w + 'x' + o.embed.h : '')
  const r = { page: name, requested: backend, url, label: o.label }
  const wall0 = Date.now()
  if (o.embed) {
    fs.mkdirSync(o.out, { recursive: true })
    const host = path.join(path.resolve(o.out), 'embed-' + name + '.html')
    fs.writeFileSync(host, '<!DOCTYPE html><html><head><meta charset="utf-8"><style>body{margin:0;background:#e9e6df;font:16px system-ui;color:#333;padding:40px}iframe{display:block;border:0;border-radius:10px;box-shadow:0 10px 30px rgba(0,0,0,.25)}</style></head><body><p>A blog post with an embedded game.</p><iframe src="' + url + '" width="' + o.embed.w + '" height="' + o.embed.h + '" allow="autoplay; fullscreen; gamepad" allowfullscreen></iframe><p>Text after the game.</p><div style="height:2000px"></div></body></html>')
    await page.goto('file://' + host, { waitUntil: 'load', timeout: 120000 })
    ctx = await (await page.waitForSelector('iframe')).contentFrame()
  } else await page.goto(url, { waitUntil: 'load', timeout: 120000 })
  try {
    await ctx.waitForFunction(() => globalThis.__playset && ['title', 'error'].includes(globalThis.__playset.state), null, { timeout: 120000, polling: 50 })
  } catch (e) {
    r.timeout = true
  }
  const s0 = await ctx.evaluate(() => JSON.parse(JSON.stringify(globalThis.__playset || {})))
  r.wall_to_title_ms = Date.now() - wall0
  r.state = s0.state
  r.backend = s0.backend
  r.adapter = s0.adapter
  r.first_frame_ms = s0.firstFrameMs
  r.phases_ms = s0.t
  fs.mkdirSync(o.out, { recursive: true })
  r.shot_title = path.join(o.out, tag + '-title.png')
  await page.waitForTimeout(450)
  await page.screenshot({ path: r.shot_title })
  if (s0.state === 'title') {
    if (o.mobile) {
      await ctx.tap('#play')
      await page.waitForTimeout(600)
      r.shot_touch_ui = path.join(o.out, tag + '-touchui.png')
      await page.screenshot({ path: r.shot_touch_ui })
    } else await ctx.click('#play')
    await page.waitForTimeout(500)
    r.covered = await ctx.evaluate(() => {
      const view = document.getElementById('view'), out = []
      for (let i = 1; i < 10; i++) for (let j = 1; j < 6; j++) {
        const x = innerWidth * i / 10, y = innerHeight * j / 6
        const e = document.elementFromPoint(x, y)
        if (e && e !== view && !e.closest('#corner, #touch')) out.push((e.id || e.className || e.tagName) + '@' + Math.round(x) + ',' + Math.round(y))
      }
      return out
    })
    const a = await ctx.evaluate(() => ({ f: globalThis.__playset.frames, s: globalThis.__playset.steps, t: performance.now() }))
    const t0 = Date.now()
    const p0 = await playerPos(ctx)
    if (o.mobile) {
      const cdp = await context.newCDPSession(page)
      const x = Math.round(o.width * 0.2), y = Math.round(o.height * 0.65)
      const tp = (dx, dy) => [{ x: x + dx, y: y + dy, id: 1, radiusX: 8, radiusY: 8, force: 1 }]
      await cdp.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: tp(0, 0) })
      for (let i = 1; i <= 6; i++) { await cdp.send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: tp(0, -10 * i) }); await page.waitForTimeout(30) }
      await page.waitForTimeout(400)
      r.shot_touch_drive = path.join(o.out, tag + '-touchdrive.png')
      await page.screenshot({ path: r.shot_touch_drive })
      await page.waitForTimeout(2000)
      await cdp.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] })
      const pt = await playerPos(ctx)
      if (p0 && pt) r.moved_touch = +dist(p0, pt).toFixed(2)
    }
    if (o.keys) {
      const plan = [[0, 'down', 'KeyW'], [1500, 'press', 'Space'], [3000, 'up', 'KeyW'], [3000, 'down', 'KeyD'], [5000, 'up', 'KeyD'], [6000, 'press', 'Space']]
      for (const [at, kind, key] of plan) {
        const wait = at - (Date.now() - t0)
        if (wait > 0) await page.waitForTimeout(wait)
        if (kind === 'down') await page.keyboard.down(key)
        else if (kind === 'up') await page.keyboard.up(key)
        else await page.keyboard.press(key)
      }
    }
    const p1 = await playerPos(ctx)
    if (p0 && p1 && o.keys) r.moved_keys = +dist(p0, p1).toFixed(2)
    if (o.gamepad) {
      const q0 = await playerPos(ctx)
      await ctx.evaluate(() => { const p = globalThis.__fakePad; p.axes[1] = -1; p.buttons[7].value = 1; p.buttons[7].pressed = true; p.timestamp++ })
      await page.waitForTimeout(600)
      await ctx.evaluate(() => { const p = globalThis.__fakePad; p.buttons[0].pressed = true; p.buttons[0].value = 1; p.timestamp++ })
      await page.waitForTimeout(150)
      await ctx.evaluate(() => { const p = globalThis.__fakePad; p.buttons[0].pressed = false; p.buttons[0].value = 0; p.axes[0] = 0.8; p.timestamp++ })
      await page.waitForTimeout(1250)
      await ctx.evaluate(() => { const p = globalThis.__fakePad; p.axes = [0, 0, 0, 0]; p.buttons[7].value = 0; p.buttons[7].pressed = false; p.timestamp++ })
      const q1 = await playerPos(ctx)
      if (q0 && q1) r.moved_pad = +dist(q0, q1).toFixed(2)
    }
    const rest = o.seconds * 1000 - (Date.now() - t0)
    if (rest > 0) await page.waitForTimeout(rest)
    const b = await ctx.evaluate(() => ({ f: globalThis.__playset.frames, s: globalThis.__playset.steps, t: performance.now(), dt: globalThis.__playset.frameDt.slice(-600), stepMs: globalThis.__playset.stepMs, renderMs: globalThis.__playset.renderMs, audio: globalThis.__playset.audio, audioPeak: globalThis.__playset.audioPeak, audioActive: globalThis.__playset.audioActive, state: globalThis.__playset.state }))
    const secs = (b.t - a.t) / 1000
    r.fps = +((b.f - a.f) / secs).toFixed(1)
    r.steps_per_s = +((b.s - a.s) / secs).toFixed(1)
    r.frame_ms = stats(b.dt)
    r.step_ms = +b.stepMs.toFixed(3)
    r.render_ms = +b.renderMs.toFixed(3)
    r.audio = b.audio
    r.audio_peak = +(b.audioPeak || 0).toFixed(3)
    r.audio_sounding_s = +(b.audioActive || 0).toFixed(2)
    r.state = b.state
    r.shot_play = path.join(o.out, tag + '-play.png')
    await page.screenshot({ path: r.shot_play })
    r.shot_canvas = path.join(o.out, tag + '-canvas.png')
    const url = await grabCanvas(ctx)
    if (url.startsWith('data:image/png;base64,')) fs.writeFileSync(r.shot_canvas, Buffer.from(url.slice(22), 'base64'))
    else { r.canvas_grab_error = url; r.shot_canvas = null }
  }
  const s1 = await ctx.evaluate(() => JSON.parse(JSON.stringify(globalThis.__playset || {})))
  r.game_errors = s1.errors || []
  r.game_log = gameLog.slice(-6)
  r.restarts = s1.restarts || 0
  r.console_errors = consoleErrors
  r.console_warnings = consoleWarnings.filter((w) => !/GPU stall due to ReadPixels|Automatic fallback to software WebGL/.test(w)).slice(0, 12)
  r.page_errors = pageErrors
  await context.close()
  return r
}

async function playerPos(page) {
  return page.evaluate(() => {
    try {
      const p = globalThis.g && globalThis.g.player
      if (!p) return null
      const v = p.pos
      return [+(v[0] ?? v.x), +(v[1] ?? v.y), +(v[2] ?? v.z)]
    } catch (e) {
      return null
    }
  })
}

function dist(a, b) {
  return Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2])
}

async function grabCanvas(page, type) {
  await page.evaluate((t) => { globalThis.__playset.grabbed = null; globalThis.__playset.grabType = t || 'image/png'; globalThis.__playset.grab = true }, type)
  try {
    await page.waitForFunction(() => globalThis.__playset.grabbed, null, { timeout: 5000 })
  } catch (e) {
    return 'timeout'
  }
  return page.evaluate(() => globalThis.__playset.grabbed)
}

async function baselineFps(browser, o) {
  const context = await browser.newContext({ viewport: { width: o.width, height: o.height }, deviceScaleFactor: 1 })
  const page = await context.newPage()
  await page.goto('data:text/html,<body style="margin:0;background:%23345"></body>')
  const r = await page.evaluate(() => new Promise((done) => {
    const dts = []
    let last = 0
    let n = 0
    const t0 = performance.now()
    const f = (t) => {
      if (last) dts.push(t - last)
      last = t
      n++
      document.body.style.background = n % 2 ? '#345' : '#354'
      if (t - t0 < 3000) requestAnimationFrame(f)
      else done({ n, secs: (t - t0) / 1000, dts })
    }
    requestAnimationFrame(f)
  }))
  await context.close()
  const st = stats(r.dts)
  return { fps: +(r.n / r.secs).toFixed(1), p50: st.p50, p95: st.p95 }
}

async function covers(o) {
  const dirs = fs.readdirSync(o.covers).map((d) => path.join(o.covers, d)).filter((d) => fs.existsSync(path.join(d, 'game.js')))
  const browser = await chromium.launch(launchOpts(PROFILES[o.profile]))
  for (const d of dirs) {
    const html = path.join(o.out, path.basename(d) + '.html')
    fs.mkdirSync(o.out, { recursive: true })
    execFileSync(o.playset, ['export', path.join(d, 'game.js'), '-o', html], { stdio: 'inherit' })
    const context = await browser.newContext({ viewport: { width: 1280, height: 720 }, deviceScaleFactor: 1 })
    const page = await context.newPage()
    await page.goto('file://' + path.resolve(html))
    await page.waitForFunction(() => globalThis.__playset && ['title', 'error'].includes(globalThis.__playset.state), null, { timeout: 120000 })
    await page.click('#play').catch(() => {})
    await page.waitForTimeout(4000)
    const url = await grabCanvas(page, 'image/jpeg')
    for (const ext of ['png', 'jpg', 'jpeg', 'webp']) fs.rmSync(path.join(d, 'cover.' + ext), { force: true })
    if (url.startsWith('data:image/jpeg;base64,')) fs.writeFileSync(path.join(d, 'cover.jpg'), Buffer.from(url.slice(23), 'base64'))
    else {
      await page.evaluate(() => { for (const id of ['corner', 'hud-hint', 'touch']) { const el = document.getElementById(id); if (el) el.hidden = true } })
      await page.screenshot({ path: path.join(d, 'cover.png') })
    }
    console.log('cover ' + path.join(d, fs.existsSync(path.join(d, 'cover.jpg')) ? 'cover.jpg' : 'cover.png'))
    await context.close()
  }
  await browser.close()
}

function launchOpts(args) {
  const o = { headless: true, args }
  if (process.env.PLAYSET_CHROME) o.executablePath = process.env.PLAYSET_CHROME
  else o.channel = 'chromium'
  return o
}

async function main() {
  const o = parseArgs(process.argv.slice(2))
  if (o.covers) return covers(o)
  if (!o.pages.length) {
    console.error('usage: node web/test/harness.js <page.html>... [--out dir] [--seconds 10] [--backends webgpu,webgl2] [--profile linux-vulkan|linux-swiftshader|mac|plain] [--http] [--label name]')
    process.exit(2)
  }
  const args = PROFILES[o.profile] || PROFILES.plain
  const browser = await chromium.launch(launchOpts(args))
  const results = []
  const baseline = await baselineFps(browser, o)
  console.log('baseline rAF on an empty page: ' + baseline.fps + ' fps, frame p50 ' + baseline.p50 + ' ms, p95 ' + baseline.p95 + ' ms')
  let server = null
  if (o.http) server = await serve(path.dirname(path.resolve(o.pages[0])))
  for (const p of o.pages) {
    const name = path.basename(p, '.html')
    const url = server ? 'http://127.0.0.1:' + server.address().port + '/' + path.basename(p) : 'file://' + path.resolve(p)
    for (const backend of o.backends) {
      const r = await runOne(browser, url, name, backend, o)
      r.profile = o.profile
      r.transport = server ? 'http' : 'file'
      r.html_bytes = fs.statSync(p).size
      results.push(r)
      const errs = r.console_errors.length + r.page_errors.length
      console.log([name.padEnd(16), ('asked ' + backend).padEnd(13), ('got ' + (r.backend || '-')).padEnd(11), ('first frame ' + r.first_frame_ms + ' ms').padEnd(22), ('fps ' + (r.fps ?? '-')).padEnd(9), ('p95 ' + (r.frame_ms ? r.frame_ms.p95 : '-') + ' ms').padEnd(13), 'audio ' + (r.audio || '-') + (r.audio_peak ? ' peak ' + r.audio_peak : ''), 'state ' + r.state, 'errors ' + errs, 'restarts ' + (r.restarts || 0), 'moved keys ' + (r.moved_keys ?? '-') + (o.gamepad ? ' pad ' + (r.moved_pad ?? '-') : '') + (o.mobile ? ' touch ' + (r.moved_touch ?? '-') : '')].join('  '))
      if (r.covered && r.covered.length) console.log('    covered: ' + r.covered.length + ' of 45 points over the canvas take the pointer: ' + r.covered.slice(0, 4).join(' '))
      for (const e of r.game_errors) console.log('    game error: ' + e.kind + ': ' + e.message + (e.line ? ' (' + e.file + ':' + e.line + ':' + e.col + ')' : ''))
      for (const e of r.console_errors.slice(0, 5)) console.log('    console.error: ' + e.slice(0, 300))
      for (const e of r.page_errors.slice(0, 5)) console.log('    pageerror: ' + e.slice(0, 300))
    }
  }
  if (server) server.close()
  await browser.close()
  const ua = { platform: process.platform, profile: o.profile, args, baseline }
  fs.mkdirSync(o.out, { recursive: true })
  const file = path.join(o.out, (o.label ? o.label + '-' : '') + 'report.json')
  fs.writeFileSync(file, JSON.stringify({ env: ua, results }, null, 1))
  console.log('report ' + file)
}

main().catch((e) => { console.error(e); process.exit(1) })
