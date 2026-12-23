(() => {
  'use strict'
  const d = document
  const $ = (s, r = d) => r.querySelector(s)
  const $$ = (s, r = d) => Array.from(r.querySelectorAll(s))
  const mq = (q) => matchMedia(q).matches
  const still = mq('(prefers-reduced-motion: reduce)')
  const fine = mq('(hover: hover) and (pointer: fine)')
  const small = mq('(max-width: 760px)')
  const lean = small || (navigator.connection && navigator.connection.saveData)
  const idle = window.requestIdleCallback || ((f) => setTimeout(f, 200))

  const nav = $('.nav')
  if (nav) {
    const onScroll = () => nav.classList.toggle('scrolled', scrollY > 12)
    addEventListener('scroll', onScroll, { passive: true })
    onScroll()
  }

  const seen = new IntersectionObserver((es) => {
    for (const e of es) if (e.isIntersecting) { e.target.classList.add('in'); seen.unobserve(e.target) }
  }, { rootMargin: '0px 0px -12% 0px', threshold: 0.12 })
  $$('[data-reveal],[data-in],[data-rise]').forEach((el) => seen.observe(el))

  function watch(el, enter, leave, opts) {
    const io = new IntersectionObserver((es) => { for (const e of es) (e.isIntersecting ? enter : leave)(e) }, opts || { threshold: 0.25 })
    io.observe(el)
    return io
  }

  function load(v) {
    if (v.dataset.loaded) return
    v.dataset.loaded = '1'
    const src = (lean && v.dataset.srcSm) || v.dataset.src
    if (src) { v.src = src; v.load() }
  }

  const visible = new Set()
  function autoplay(v, frame) {
    if (still) return
    const box = frame || v
    v.addEventListener('playing', () => v.classList.add('on'))
    new IntersectionObserver((es) => { if (es[0].isIntersecting) load(v) }, { rootMargin: '400px 0px' }).observe(box)
    watch(box, () => { visible.add(v); if (!d.hidden) v.play().catch(() => {}) }, () => { visible.delete(v); v.pause() })
  }
  d.addEventListener('visibilitychange', () => {
    for (const v of visible) d.hidden ? v.pause() : v.play().catch(() => {})
  })
  $$('video[data-autoplay]').forEach((v) => autoplay(v, v.closest('.media-frame,.how-media')))

  const stage = $('[data-stage]')
  if (stage) hero(stage)

  function hero(stage) {
    const win = $('.window', stage)
    const loop = $('video.loop', stage)
    const glow = $('.glow canvas', stage)
    const poster = $('.poster img', stage)
    const play = $('[data-play]', stage)
    const ctx = glow && glow.getContext('2d', { willReadFrequently: false })
    let onScreen = true
    let frame = null
    let gate = null

    const paint = (src) => { try { ctx.globalAlpha = 0.18; ctx.drawImage(src, 0, 0, glow.width, glow.height) } catch (e) {} }
    if (ctx && poster) {
      const first = () => { ctx.globalAlpha = 1; try { ctx.drawImage(poster, 0, 0, glow.width, glow.height) } catch (e) {} }
      const ready = () => idle(() => (poster.decode ? poster.decode() : Promise.resolve()).then(first, first))
      poster.complete ? ready() : poster.addEventListener('load', ready, { once: true })
    }

    let glowTimer = 0
    const glowTick = () => {
      if (!loop.paused && onScreen && !frame) paint(loop)
      glowTimer = setTimeout(glowTick, 120)
    }

    if (!still && loop) {
      const start = () => idle(() => {
        load(loop)
        loop.addEventListener('playing', () => { loop.classList.add('on'); if (!glowTimer && !lean) glowTimer = setTimeout(glowTick, 600) })
        if (onScreen && !d.hidden) loop.play().catch(() => {})
      })
      d.readyState === 'complete' ? start() : addEventListener('load', start, { once: true })
    }

    watch(stage, () => {
      onScreen = true
      if (frame) gate && gate.open()
      else if (loop && loop.dataset.loaded && !d.hidden) loop.play().catch(() => {})
    }, () => {
      onScreen = false
      if (loop) loop.pause()
      if (frame) pauseGame()
    }, { threshold: 0.08 })
    d.addEventListener('visibilitychange', () => {
      if (d.hidden) { loop && loop.pause(); return }
      if (onScreen && !frame && loop && loop.dataset.loaded) loop.play().catch(() => {})
    })

    if (fine && !still) {
      let tx = 0, ty = 0, cx = 0, cy = 0, raf = 0
      const step = () => {
        cx += (tx - cx) * 0.06; cy += (ty - cy) * 0.06
        win.style.setProperty('--ry', (cx * 5).toFixed(3) + 'deg')
        win.style.setProperty('--rx', (-cy * 3.5).toFixed(3) + 'deg')
        win.style.setProperty('--sheen', (0.55 + cx * 0.35).toFixed(3))
        raf = Math.abs(tx - cx) + Math.abs(ty - cy) > 0.001 ? requestAnimationFrame(step) : 0
      }
      const kick = () => { if (!raf) raf = requestAnimationFrame(step) }
      d.querySelector('.hero').addEventListener('pointermove', (e) => {
        if (frame) return
        const r = win.getBoundingClientRect()
        tx = Math.max(-1, Math.min(1, (e.clientX - (r.left + r.width / 2)) / (innerWidth / 2)))
        ty = Math.max(-1, Math.min(1, (e.clientY - (r.top + r.height / 2)) / (innerHeight / 2)))
        kick()
      })
      d.querySelector('.hero').addEventListener('pointerleave', () => { tx = 0; ty = 0; kick() })
    }

    const canRender = () => {
      if (navigator.gpu) return true
      try { return !!d.createElement('canvas').getContext('webgl2') } catch (e) { return false }
    }

    function pauseGame() {
      try { frame.contentWindow.dispatchEvent(new Event('blur')) } catch (e) {}
      gate && gate.close()
    }

    function makeGate(w) {
      const raf = w.requestAnimationFrame.bind(w)
      let shut = false
      let held = []
      w.requestAnimationFrame = (cb) => {
        if (shut) { held.push(cb); return 0 }
        return raf(cb)
      }
      return {
        close() { shut = true },
        open() { if (!shut) return; shut = false; const h = held; held = []; h.forEach((cb) => raf(cb)) }
      }
    }

    if (play && !(mq('(pointer: coarse)') || small)) {
      play.addEventListener('click', (e) => {
        e.preventDefault()
        if (frame) return
        if (!canRender()) {
          const n = d.createElement('div')
          n.className = 'nogl'
          n.innerHTML = 'This browser has neither WebGPU nor WebGL2, so the game cannot start here. The loop above is a recording of the same game.'
          win.appendChild(n)
          return
        }
        if (loop) loop.pause()
        frame = d.createElement('iframe')
        frame.title = 'Palm Cove Grand Prix, playable'
        frame.allow = 'autoplay; fullscreen; gamepad'
        frame.src = play.getAttribute('href') + '#autoplay=1'
        frame.addEventListener('load', () => {
          try { gate = makeGate(frame.contentWindow) } catch (err) { gate = null }
          frame.focus()
          try { frame.contentWindow.focus() } catch (err) {}
        })
        win.appendChild(frame)
        stage.classList.add('playing')
        win.style.setProperty('--rx', '0deg')
        win.style.setProperty('--ry', '0deg')
      })
      const close = $('[data-close]', stage)
      if (close) close.addEventListener('click', () => {
        if (!frame) return
        frame.remove()
        frame = null
        gate = null
        stage.classList.remove('playing')
        if (loop && loop.dataset.loaded && onScreen) loop.play().catch(() => {})
        play.focus()
      })
    }
  }

  const bento = $('.bento')
  if (bento) gallery(bento)

  function gallery(root) {
    const cards = $$('.card', root)
    let hover = null
    let spotlight = null
    const clipOf = (c) => {
      let v = $('video', c)
      if (!v) {
        v = d.createElement('video')
        v.muted = true; v.loop = true; v.playsInline = true; v.preload = 'auto'
        v.setAttribute('aria-hidden', 'true')
        v.src = c.dataset.clip
        $('.media', c).appendChild(v)
      }
      return v
    }
    const on = (c) => {
      const v = clipOf(c)
      v.play().then(() => c.classList.add('on-air')).catch(() => {})
    }
    const off = (c) => {
      c.classList.remove('on-air')
      const v = $('video', c)
      if (v) setTimeout(() => { if (!c.classList.contains('on-air')) v.pause() }, 700)
    }
    if (fine) {
      cards.forEach((c) => {
        c.addEventListener('pointerenter', () => { hover = c; spotlight && off(spotlight); on(c) })
        c.addEventListener('pointerleave', () => { hover = null; off(c); c.style.removeProperty('--tx'); c.style.removeProperty('--ty') })
        if (!still) c.addEventListener('pointermove', (e) => {
          const r = c.getBoundingClientRect()
          c.style.setProperty('--ty', (((e.clientX - r.left) / r.width - 0.5) * 4).toFixed(2) + 'deg')
          c.style.setProperty('--tx', (-((e.clientY - r.top) / r.height - 0.5) * 4).toFixed(2) + 'deg')
        })
      })
    }
    if (still) return
    let inView = false
    let timer = 0
    let i = 0
    const order = cards.filter((c) => c.dataset.clip)
    const next = () => {
      clearTimeout(timer)
      if (!inView || d.hidden) return
      if (!hover) {
        if (spotlight) off(spotlight)
        spotlight = order[i % order.length]
        i++
        on(spotlight)
      }
      timer = setTimeout(next, 4200)
    }
    if (small) {
      const io = new IntersectionObserver((es) => {
        for (const e of es) {
          if (e.intersectionRatio > 0.75) { if (spotlight && spotlight !== e.target) off(spotlight); spotlight = e.target; on(e.target) }
          else if (e.target === spotlight && e.intersectionRatio < 0.4) { off(e.target); spotlight = null }
        }
      }, { threshold: [0, 0.4, 0.75] })
      cards.forEach((c) => io.observe(c))
      return
    }
    watch(root, () => { if (!inView) { inView = true; next() } }, () => { inView = false; clearTimeout(timer); if (spotlight) { off(spotlight); spotlight = null } }, { threshold: 0.2 })
    d.addEventListener('visibilitychange', () => { if (!d.hidden && inView) next() })
  }

  const chapters = $('.chapters[data-for]')
  if (chapters) {
    const v = d.getElementById(chapters.dataset.for)
    const items = $$('li', chapters)
    const ts = items.map((li) => +li.dataset.t)
    if (v && !still) {
      chapters.classList.add('synced')
      let cur = -1
      v.addEventListener('timeupdate', () => {
        let k = 0
        for (let j = 0; j < ts.length; j++) if (v.currentTime >= ts[j] - 0.05) k = j
        if (k !== cur) { items.forEach((li, j) => li.classList.toggle('on', j === k)); cur = k }
      })
      items.forEach((li) => li.addEventListener('click', () => { load(v); v.currentTime = +li.dataset.t + 0.01; v.play().catch(() => {}) }))
    }
  }

  $$('.tabbed').forEach((box) => {
    const tabs = $('.tabs', box)
    const btns = $$('button', tabs)
    const panels = $$('.panel', box)
    tabs.hidden = false
    const pick = (k) => {
      btns.forEach((b, j) => { b.setAttribute('aria-selected', j === k ? 'true' : 'false'); b.tabIndex = j === k ? 0 : -1 })
      panels.forEach((p, j) => { p.hidden = j !== k })
    }
    btns.forEach((b, j) => {
      b.addEventListener('click', () => pick(j))
      b.addEventListener('keydown', (e) => {
        if (e.key !== 'ArrowRight' && e.key !== 'ArrowLeft') return
        const k = (j + (e.key === 'ArrowRight' ? 1 : btns.length - 1)) % btns.length
        pick(k); btns[k].focus()
      })
    })
    const ua = (navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || navigator.userAgent
    pick(/win/i.test(ua) ? 2 : /linux|x11/i.test(ua) && !/android/i.test(ua) ? 1 : 0)
  })

  $$('.copy').forEach((b) => b.addEventListener('click', () => {
    const pre = $('pre', b.closest('.code'))
    const text = $$('.cmd', pre).map((s) => s.textContent).join('\n') || pre.textContent
    if (!navigator.clipboard) return
    navigator.clipboard.writeText(text).then(() => {
      b.classList.add('done')
      b.setAttribute('aria-label', 'Copied')
      setTimeout(() => { b.classList.remove('done'); b.setAttribute('aria-label', 'Copy commands') }, 1600)
    }).catch(() => {})
  }))

  const tools = $$('.tools li')
  if (tools.length) {
    const io = new IntersectionObserver((es) => { for (const e of es) if (e.isIntersecting) e.target.classList.add('in') }, { rootMargin: '0px 0px -35% 0px' })
    tools.forEach((li) => io.observe(li))
  }
})()
