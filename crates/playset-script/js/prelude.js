"use strict";
(function () {
  const NAMES = Array.isArray(globalThis.__ps_ops) ? globalThis.__ps_ops : Object.keys(globalThis.__ops || {});
  const OPS_OBJ = globalThis.__ops;
  const call = typeof globalThis.__ps === "function" ? globalThis.__ps : (id, ...a) => OPS_OBJ[NAMES[id]](...a);
  const OP = {};
  NAMES.forEach((n, i) => { OP[n] = i; });

  const SAFE = new Set(["then", "toJSON", "constructor", "valueOf", "toString", "inspect", "length", "prototype", "__proto__", "nodeType", "$$typeof", "asymmetricMatch", "@@__IMMUTABLE_ITERABLE__@@"]);

  function editDistance(a, b) {
    a = a.toLowerCase(); b = b.toLowerCase();
    const m = a.length, n = b.length;
    let prev = new Array(n + 1), cur = new Array(n + 1);
    for (let j = 0; j <= n; j++) prev[j] = j;
    for (let i = 1; i <= m; i++) {
      cur[0] = i;
      for (let j = 1; j <= n; j++) {
        const c = a[i - 1] === b[j - 1] ? 0 : 1;
        cur[j] = Math.min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + c);
      }
      const t = prev; prev = cur; cur = t;
    }
    return prev[n];
  }

  function closest(name, list) {
    const n = String(name).toLowerCase().replace(/[_\- ]/g, "");
    let best = null, bd = 1e9;
    for (const o of list) {
      const on = o.toLowerCase().replace(/[_\- ]/g, "");
      const d = on === n ? 0 : editDistance(n, on);
      const limit = Math.max(1, Math.min(3, Math.floor(n.length / 3)));
      if (d <= limit && d < bd) { bd = d; best = o; }
    }
    return best;
  }

  function guard(label, knownFn) {
    return new Proxy({}, {
      get(t, k) {
        if (typeof k === "symbol" || SAFE.has(k)) return undefined;
        const s = closest(k, knownFn());
        if (s) throw new Error(label + "." + k + " does not exist. Did you mean " + label + "." + s + "?");
        return undefined;
      },
    });
  }

  let rs = (call(OP.seed) >>> 0) ^ 0x9e3779b9;
  function rand() {
    rs = (rs + 0x6d2b79f5) | 0;
    let t = rs;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  }
  Math.random = rand;

  const ents = new Map();
  const H = new Map();
  const updates = [];
  const jsTweens = [];
  let botFn = null;
  let tickCount = 0;

  function E(id) {
    if (id === null || id === undefined || id < 0) return null;
    let e = ents.get(id);
    if (!e) { e = new Entity(id); ents.set(id, e); }
    return e;
  }

  function isVecLike(v) {
    return v && typeof v === "object" && (Array.isArray(v) || (typeof v.length === "number" && v.length >= 2) || ("x" in v && "z" in v));
  }

  function V(v, what) {
    if (v instanceof Entity) return v.position();
    if (typeof v === "number") return [v, v, v];
    if (v && typeof v === "object") {
      if (Array.isArray(v) || typeof v.length === "number") {
        if (v.length === 2) return [+v[0], 0, +v[1]];
        if (v.length >= 3) return [+v[0], +v[1], +v[2]];
      }
      if ("x" in v || "y" in v || "z" in v) return [+(v.x || 0), +(v.y || 0), +(v.z || 0)];
    }
    throw new Error((what || "position") + " must be [x, y, z] (metres) or an entity, got " + describe(v));
  }

  function describe(v) {
    if (v === undefined) return "undefined";
    if (v === null) return "null";
    if (v instanceof Entity) return "an entity";
    if (Array.isArray(v)) return "[" + v.join(", ") + "]";
    if (typeof v === "object") { try { return JSON.stringify(v).slice(0, 60); } catch (e) { return "an object"; } }
    return JSON.stringify(v);
  }

  function N(v) {
    if (v instanceof Entity) return v.id;
    if (Array.isArray(v)) return v.map(N);
    if (v && typeof v === "object" && Object.getPrototypeOf(v) === Object.prototype) {
      const o = {};
      for (const k in v) {
        const x = v[k];
        if (typeof x === "function" || x === undefined) continue;
        o[k] = N(x);
      }
      return o;
    }
    if (v && typeof v === "object" && typeof v.length === "number") return Array.from(v);
    return v;
  }

  function opts(o, what) {
    if (o === undefined || o === null) return null;
    if (typeof o !== "object" || Array.isArray(o) || o instanceof Entity) throw new Error(what + " expects an options object like { at: [0, 1, 0] }, got " + describe(o));
    const out = {};
    for (const k in o) {
      const x = o[k];
      if (k === "data" || typeof x === "function" || x === undefined) continue;
      out[k] = N(x);
    }
    return out;
  }

  function callerLine() {
    const s = new Error().stack || "";
    const re = /([^\s()\/\\]+\.js):(\d+)/g;
    let m;
    while ((m = re.exec(s)) !== null) if (m[1] !== "prelude.js") return +m[2];
    return null;
  }

  function live(id, prop) {
    const t = call(OP.get, id, prop);
    return new Proxy(t, {
      get(a, k) {
        if (k === "x") return a[0];
        if (k === "y") return a[1];
        if (k === "z") return a[2];
        return a[k];
      },
      set(a, k, val) {
        const i = k === "x" || k === "0" ? 0 : k === "y" || k === "1" ? 1 : k === "z" || k === "2" ? 2 : -1;
        if (i < 0) { a[k] = val; return true; }
        if (typeof val !== "number" || !isFinite(val)) throw new Error("e." + prop + "." + k + " must be a number, got " + describe(val));
        a[i] = val;
        call(OP.set, id, prop, [a[0], a[1], a[2]]);
        return true;
      },
    });
  }

  function handler(id, fn) { H.set(id, fn); return id; }

  function needFn(fn, what) {
    if (typeof fn !== "function") throw new Error(what + " needs a function as its last argument, e.g. " + what + "(() => { ... })");
  }

  const ENTITY_API = [];

  class Entity {
    constructor(id) { this.id = id; this.data = {}; }
    position() { return call(OP.get, this.id, "pos"); }
    get pos() { return live(this.id, "pos"); }
    set pos(v) { call(OP.set, this.id, "pos", V(v, "e.pos")); }
    get x() { return call(OP.get, this.id, "x"); }
    set x(v) { call(OP.set, this.id, "x", +v); }
    get y() { return call(OP.get, this.id, "y"); }
    set y(v) { call(OP.set, this.id, "y", +v); }
    get z() { return call(OP.get, this.id, "z"); }
    set z(v) { call(OP.set, this.id, "z", +v); }
    get vel() { return live(this.id, "vel"); }
    set vel(v) { call(OP.set, this.id, "vel", V(v, "e.vel")); }
    get rot() { return call(OP.get, this.id, "rot"); }
    set rot(v) { call(OP.set, this.id, "rot", N(v)); }
    get yaw() { return call(OP.get, this.id, "rot"); }
    set yaw(v) { call(OP.set, this.id, "rot", +v); }
    get scale() { return live(this.id, "scale"); }
    set scale(v) { call(OP.set, this.id, "scale", typeof v === "number" ? v : V(v, "e.scale")); }
    get color() { return call(OP.get, this.id, "color"); }
    set color(v) { call(OP.set, this.id, "color", N(v)); }
    get emissive() { return call(OP.get, this.id, "emissive"); }
    set emissive(v) { call(OP.set, this.id, "emissive", +v); }
    get visible() { return call(OP.get, this.id, "visible"); }
    set visible(v) { call(OP.set, this.id, "visible", !!v); }
    get health() { return call(OP.get, this.id, "health"); }
    set health(v) { call(OP.set, this.id, "health", +v); }
    get maxHealth() { return call(OP.get, this.id, "maxHealth"); }
    set maxHealth(v) { call(OP.set, this.id, "maxHealth", +v); }
    get tags() { return call(OP.get, this.id, "tags"); }
    get prefab() { return call(OP.get, this.id, "prefab"); }
    get grounded() { return call(OP.get, this.id, "grounded"); }
    get speed() { return call(OP.get, this.id, "speed"); }
    get state() { return call(OP.get, this.id, "state"); }
    get forward() { return call(OP.get, this.id, "forward"); }
    get home() { return call(OP.get, this.id, "home"); }
    get alive() { return call(OP.alive, this.id); }
    get label() { return call(OP.get, this.id, "label"); }
    set label(v) { call(OP.set, this.id, "label", v === null || v === undefined ? null : String(v)); }
    set bar(v) { call(OP.set, this.id, "bar", !!v); }
    get value() { return call(OP.get, this.id, "value"); }
    set value(v) { call(OP.set, this.id, "value", +v); }
    set spin(v) { call(OP.set, this.id, "spin", N(v)); }
    set bob(v) { call(OP.set, this.id, "bob", +v); }
    set light(v) { call(OP.set, this.id, "light", N(v)); }
    get action() { return call(OP.get, this.id, "action"); }
    set action(v) { call(OP.set, this.id, "action", typeof v === "boolean" ? v : +v); }
    get open() { return call(OP.get, this.id, "action") > 0.5; }
    set open(v) { g.tween(this, { action: v ? 1 : 0 }, { time: 0.4, ease: "backOut" }); }
    get muzzle() { return call(OP.get, this.id, "muzzle"); }
    set ai(v) { call(OP.set_ai, this.id, v ? (typeof v === "string" ? v : opts(v, "e.ai")) : null); }
    get ai() { return call(OP.get, this.id, "ai"); }
    has(tag) { return call(OP.has, this.id, String(tag)); }
    tag(t) { call(OP.tag, this.id, String(t), true); return this; }
    untag(t) { call(OP.tag, this.id, String(t), false); return this; }
    destroy() { if (ents.has(this.id)) { call(OP.destroy, this.id); ents.delete(this.id); } }
    remove() { this.destroy(); }
    onTouch(tag, fn) {
      if (typeof tag === "function") { fn = tag; tag = null; }
      needFn(fn, "e.onTouch");
      return handler(call(OP.on, "touch", this.id, tag), (a, b) => fn(E(b), E(a)));
    }
    onLeave(tag, fn) {
      if (typeof tag === "function") { fn = tag; tag = null; }
      needFn(fn, "e.onLeave");
      return handler(call(OP.on, "leave", this.id, tag), (a, b) => fn(E(b), E(a)));
    }
    onDeath(fn) { needFn(fn, "e.onDeath"); return handler(call(OP.on, "death", this.id), (a) => fn(E(a))); }
    onHit(fn) { needFn(fn, "e.onHit"); return handler(call(OP.on, "hit", this.id), (a, b, x) => fn(x, E(a))); }
    onLand(fn) { needFn(fn, "e.onLand"); return handler(call(OP.on, "land", this.id), (a, b, x) => fn(x)); }
    onJump(fn) { needFn(fn, "e.onJump"); return handler(call(OP.on, "jump", this.id), () => fn()); }
    onShoot(fn) { needFn(fn, "e.onShoot"); return handler(call(OP.on, "shoot", this.id), (a, b, x) => fn(E(x))); }
    push(v) { call(OP.push, this.id, V(v, "e.push")); return this; }
    jump(speed) { const v = call(OP.get, this.id, "vel"); call(OP.set, this.id, "vel", [v[0], speed === undefined ? 9 : +speed, v[2]]); return this; }
    moveTo(p, o) { return g.tween(this, { pos: V(p, "e.moveTo") }, o); }
    tween(props, o) { return g.tween(this, props, o); }
    lookAt(t) { call(OP.look_at, this.id, V(t, "e.lookAt")); return this; }
    dist(t) { return g.dist(this, t); }
    dirTo(t) { return g.dir(this, t); }
    damage(n, from) { call(OP.damage, this.id, n === undefined ? 1 : +n, from instanceof Entity ? from.id : null); return this; }
    hurt(n, from) { return this.damage(n, from); }
    heal(n) { call(OP.heal, this.id, n === undefined ? 1 : +n); return this; }
    kill() { call(OP.kill, this.id); return this; }
    squash(n) { call(OP.squash, this.id, n === undefined ? 0.3 : +n); return this; }
    swing() { return call(OP.swing, this.id); }
    flash(color, secs) { call(OP.flash_entity, this.id, N(color === undefined ? "white" : color), secs === undefined ? 0.18 : +secs); return this; }
    attach(parent, offset) { call(OP.attach, this.id, parent ? parent.id : null, offset ? V(offset) : [0, 0, 0]); return this; }
    detach() { call(OP.attach, this.id, null); return this; }
    shoot(dirOrTarget, o) {
      o = o || {};
      const from = this.position();
      let d;
      if (dirOrTarget instanceof Entity || (isVecLike(dirOrTarget) && o.at === undefined && !o.dir)) {
        const t = V(dirOrTarget);
        d = dirOrTarget instanceof Entity ? g.dir(from, [t[0], t[1] + 0.5, t[2]]) : g.norm(t);
        if (!(dirOrTarget instanceof Entity) && o.target) d = g.dir(from, o.target);
      } else {
        d = this.forward;
      }
      const speed = o.speed === undefined ? 18 : +o.speed;
      const m = call(OP.get, this.id, "muzzle");
      const start = [m[0] + d[0] * 0.2, m[1] + d[1] * 0.2, m[2] + d[2] * 0.2];
      const p = Object.assign({}, o, { owner: this.id });
      delete p.speed; delete p.dir; delete p.target;
      return E(call(OP.shoot, start, [d[0] * speed, d[1] * speed, d[2] * speed], opts(p, "e.shoot")));
    }
    toString() { return "Entity(" + this.id + " " + this.prefab + ")"; }
  }
  for (const k of Object.getOwnPropertyNames(Entity.prototype)) if (k !== "constructor") ENTITY_API.push(k);
  ENTITY_API.push("id", "data");
  Object.setPrototypeOf(Entity.prototype, guard("e", () => ENTITY_API));

  const EASE = {
    linear: (t) => t,
    quadin: (t) => t * t,
    quadout: (t) => 1 - (1 - t) * (1 - t),
    quadinout: (t) => (t < 0.5 ? 2 * t * t : 1 - Math.pow(-2 * t + 2, 2) / 2),
    cubicout: (t) => 1 - Math.pow(1 - t, 3),
    sineinout: (t) => -(Math.cos(Math.PI * t) - 1) / 2,
    backout: (t) => 1 + 2.70158 * Math.pow(t - 1, 3) + 1.70158 * Math.pow(t - 1, 2),
    bounceout: (t) => { const n = 7.5625, d = 2.75; if (t < 1 / d) return n * t * t; if (t < 2 / d) return n * (t -= 1.5 / d) * t + 0.75; if (t < 2.5 / d) return n * (t -= 2.25 / d) * t + 0.9375; return n * (t -= 2.625 / d) * t + 0.984375; },
    elasticout: (t) => (t <= 0 || t >= 1 ? t : Math.pow(2, -10 * t) * Math.sin((t * 10 - 0.75) * (2 * Math.PI / 3)) + 1),
  };
  function easeFn(name) {
    if (!name) return EASE.quadinout;
    let n = String(name).toLowerCase().replace(/[_\- ]/g, "").replace(/^ease/, "");
    for (const d of ["inout", "out", "in"]) if (n.startsWith(d) && n.length > d.length) { n = n.slice(d.length) + d; break; }
    return EASE[n] || EASE[n + "out"] || EASE.quadinout;
  }

  function stepJsTweens(dt) {
    for (let i = jsTweens.length - 1; i >= 0; i--) {
      const tw = jsTweens[i];
      if (tw.delay > 0) { tw.delay -= dt; continue; }
      if (!tw.from) { tw.from = {}; for (const k in tw.to) tw.from[k] = +tw.obj[k] || 0; }
      tw.t = Math.min(1, tw.t + dt / tw.time);
      const lin = tw.back ? 1 - tw.t : tw.t;
      const k = tw.ease(lin);
      for (const key in tw.to) tw.obj[key] = tw.from[key] + (tw.to[key] - tw.from[key]) * k;
      if (tw.t >= 1) {
        if (tw.yoyo) { tw.back = !tw.back; tw.t = 0; }
        else if (tw.loop) { tw.t = 0; }
        else { jsTweens.splice(i, 1); if (tw.done) tw.done(tw.obj); }
      }
    }
  }

  const ui = {
    text(t, o) { call(OP.ui, "text", typeof t === "number" ? t : String(t), opts(o, "g.ui.text")); },
    bar(v, o) { call(OP.ui, "bar", +v, opts(o, "g.ui.bar")); },
    rect(o) { call(OP.ui, "rect", null, opts(o, "g.ui.rect")); },
  };
  Object.setPrototypeOf(ui, guard("g.ui", () => ["text", "bar", "rect"]));

  function camMode(mode) {
    return (target, o) => {
      if (target && !(target instanceof Entity) && !isVecLike(target) && typeof target === "object" && o === undefined) { o = target; target = null; }
      call(OP.camera, mode, target instanceof Entity ? target.id : target ? V(target, "g.camera." + mode) : null, opts(o, "g.camera." + mode));
    };
  }
  const camera = {
    follow: camMode("follow"),
    chase: camMode("chase"),
    orbit: camMode("orbit"),
    topdown: camMode("topdown"),
    side: camMode("side"),
    fixed(eye, target, o) { call(OP.camera, "fixed", target ? (target instanceof Entity ? target.id : V(target)) : [0, 0, 0], Object.assign(opts(o, "g.camera.fixed") || {}, { eye: V(eye, "g.camera.fixed(eye)") })); },
    shake(scale) { call(OP.camera, "shake", +scale); },
    get yaw() { return call(OP.camera_get).yaw; },
    get eye() { return call(OP.camera_get).eye; },
    get mode() { return call(OP.camera_get).mode; },
  };
  Object.setPrototypeOf(camera, guard("g.camera", () => ["follow", "chase", "orbit", "topdown", "side", "fixed", "shake", "yaw", "eye", "mode"]));

  function toTimer(secs, fn, every, times, what) {
    needFn(fn, what);
    if (typeof secs !== "number" || !isFinite(secs)) throw new Error(what + "(seconds, fn): seconds must be a number, got " + describe(secs));
    const h = call(OP.timer, secs, every, times === undefined ? null : times);
    let count = 0;
    H.set(h, () => {
      count++;
      if (every === null || (times !== undefined && count >= times)) H.delete(h);
      fn();
    });
    return { id: h, cancel() { call(OP.off, h); H.delete(h); }, stop() { this.cancel(); } };
  }

  const g = {
    title(t, o) { call(OP.title, String(t), o && o.controls ? String(o.controls) : null); if (o && o.goal) g.goal(o.goal); },
    goal(t) { call(OP.goal, String(t)); },
    world(o) { call(OP.world, opts(o, "g.world")); },
    rules(o) { call(OP.rules, opts(o, "g.rules")); },
    hud(o) { call(OP.hud, typeof o === "boolean" ? o : opts(o, "g.hud")); },
    track(o) { return call(OP.track, opts(o, "g.track")); },
    laps(n) { call(OP.laps, +n); },
    spawn(name, o) {
      if (typeof name === "object" && name !== null && !Array.isArray(name)) { o = name; name = o.prefab || o.type || o.model; o = Object.assign({}, o); delete o.prefab; delete o.type; delete o.model; }
      if (typeof name !== "string") throw new Error("g.spawn(prefab, opts): prefab must be a name like \"tree\" or \"box\", got " + describe(name));
      const p = opts(o, "g.spawn") || {};
      if (p.line === undefined) { const l = callerLine(); if (l !== null) p.line = l; }
      const e = E(call(OP.spawn, name, p));
      if (o && o.data && typeof o.data === "object") e.data = o.data;
      return e;
    },
    race(o) { const r = call(OP.race, opts(o, "g.race")); return { player: E(r.player), rivals: r.rivals.map(E) }; },
    scatter(names, o) { return call(OP.scatter, N(names), opts(o, "g.scatter")).map(E); },
    model(name, parts) { call(OP.model, String(name), N(parts)); return name; },
    find(tag, near) { return E(call(OP.find, String(tag), near === undefined ? null : V(near))); },
    get(tag) { return g.find(tag); },
    all(tag) { return call(OP.all, tag === undefined ? null : String(tag)).map(E); },
    near(pos, radius, tag) { return call(OP.near, V(pos, "g.near(pos)"), radius === undefined ? 5 : +radius, tag === undefined ? null : String(tag)).map(E); },
    nearest(tag, pos) { return E(call(OP.find, String(tag), V(pos, "g.nearest(tag, pos)"))); },
    count(tag) { return call(OP.count, String(tag)); },
    get player() { return E(call(OP.game_get, "player")); },
    camera,
    ui,
    onUpdate(fn) { needFn(fn, "g.onUpdate"); updates.push(fn); return fn; },
    update(fn) { return g.onUpdate(fn); },
    after(secs, fn) { return toTimer(secs, fn, null, undefined, "g.after"); },
    every(secs, fn, times) { return toTimer(secs, fn, secs, times, "g.every"); },
    onTouch(a, b, fn) {
      if (typeof b === "function") { fn = b; b = null; }
      needFn(fn, "g.onTouch");
      const subj = a instanceof Entity ? a.id : String(a);
      return handler(call(OP.on, "touch", subj, b === null ? null : String(b)), (x, y) => fn(E(x), E(y)));
    },
    onLeave(a, b, fn) {
      if (typeof b === "function") { fn = b; b = null; }
      needFn(fn, "g.onLeave");
      return handler(call(OP.on, "leave", a instanceof Entity ? a.id : String(a), b === null ? null : String(b)), (x, y) => fn(E(x), E(y)));
    },
    onDeath(tag, fn) { needFn(fn, "g.onDeath"); return handler(call(OP.on, "death", String(tag)), (a) => fn(E(a))); },
    onHit(tag, fn) { needFn(fn, "g.onHit"); return handler(call(OP.on, "hit", String(tag)), (a, b, x) => fn(E(a), x)); },
    onKey(key, fn) { needFn(fn, "g.onKey"); return handler(call(OP.on, "key", null, null, String(key)), () => fn()); },
    onKeyUp(key, fn) { needFn(fn, "g.onKeyUp"); return handler(call(OP.on, "keyup", null, null, String(key)), () => fn()); },
    onClick(fn) { needFn(fn, "g.onClick"); return handler(call(OP.on, "click"), (a) => fn(E(a), call(OP.game_get, "click"))); },
    onStart(fn) { needFn(fn, "g.onStart"); return handler(call(OP.on, "start"), () => fn()); },
    onWin(fn) { needFn(fn, "g.onWin"); return handler(call(OP.on, "win"), () => fn()); },
    onLose(fn) { needFn(fn, "g.onLose"); return handler(call(OP.on, "lose"), () => fn()); },
    onLap(fn) { needFn(fn, "g.onLap"); return handler(call(OP.on, "timer", null, null, "lap"), (lap, t) => fn(lap, t)); },
    off(h) { const id = typeof h === "object" && h ? h.id : h; call(OP.off, id); H.delete(id); },
    countdown(secs, fn) {
      const h = call(OP.countdown, +secs, typeof fn === "function");
      if (typeof fn === "function") H.set(h, () => fn());
    },
    get score() { return call(OP.game_get, "score"); },
    set score(v) { call(OP.game_set, "score", +v); },
    get lives() { return call(OP.game_get, "lives"); },
    set lives(v) { call(OP.game_set, "lives", +v); },
    get health() { return call(OP.game_get, "health"); },
    set health(v) { call(OP.game_set, "health", +v); },
    get maxHealth() { return call(OP.game_get, "maxHealth"); },
    set maxHealth(v) { call(OP.game_set, "maxHealth", +v); },
    get time() { return call(OP.game_get, "time"); },
    get timeLeft() { return call(OP.game_get, "timeLeft"); },
    get dt() { return call(OP.game_get, "dt"); },
    get frame() { return call(OP.game_get, "frame"); },
    get state() { return call(OP.game_get, "state"); },
    get lap() { return call(OP.game_get, "lap"); },
    get place() { return call(OP.game_get, "place"); },
    win(msg) { call(OP.win, msg === undefined ? null : String(msg)); },
    lose(msg) { call(OP.lose, msg === undefined ? null : String(msg)); },
    restart() { call(OP.restart); },
    shake(a) { call(OP.shake, a === undefined ? 0.4 : +a); },
    hitstop(s) { call(OP.hitstop, s === undefined ? 0.06 : +s); },
    slowmo(scale, secs) { call(OP.slowmo, scale === undefined ? 0.3 : +scale, secs === undefined ? 1 : +secs); },
    flash(color, secs, alpha) { call(OP.flash, color === undefined ? null : N(color), secs === undefined ? 0.25 : +secs, alpha === undefined ? 0.5 : +alpha); },
    fx(name, pos, o) { call(OP.fx, String(name), V(pos, "g.fx(name, pos)"), opts(o, "g.fx")); },
    banner(text, secs) { call(OP.banner, String(text), secs === undefined ? 1.6 : +secs); },
    popup(pos, text, color) { call(OP.popup, V(pos, "g.popup(pos, text)"), String(text), color === undefined ? null : N(color)); },
    tween(target, props, o) {
      o = o || {};
      if (typeof o === "number") o = { time: o };
      const done = o.done || o.then || o.onDone;
      if (target instanceof Entity) {
        const p = {};
        for (const k in props) p[k] = N(props[k]);
        const r = call(OP.tween, target.id, p, opts(o, "g.tween"), typeof done === "function");
        if (typeof done === "function") H.set(r[1], () => { H.delete(r[1]); done(target); });
        return { id: r[0], cancel() { call(OP.off, r[0]); }, stop() { call(OP.off, r[0]); } };
      }
      if (!target || typeof target !== "object") throw new Error("g.tween(target, props, opts): target must be an entity or an object, got " + describe(target));
      const tw = { obj: target, to: props, t: 0, time: Math.max(1e-4, o.time === undefined ? 0.5 : +o.time), delay: +(o.delay || 0), ease: easeFn(o.ease), loop: !!o.loop, yoyo: !!o.yoyo, back: false, done: typeof done === "function" ? done : null, from: null };
      jsTweens.push(tw);
      return { cancel() { const i = jsTweens.indexOf(tw); if (i >= 0) jsTweens.splice(i, 1); }, stop() { this.cancel(); } };
    },
    sfx(name, o) { call(OP.sfx, String(name), opts(o, "g.sfx")); },
    music(style, o) { call(OP.music, String(style), opts(o, "g.music")); },
    stopMusic() { call(OP.music_stop); },
    musicIntensity(v) { call(OP.music_intensity, +v); },
    loop(name, o) {
      const id = call(OP.loop_start, String(name), opts(o, "g.loop"));
      return { set(p) { call(OP.loop_set, id, opts(p, "loop.set")); }, stop() { call(OP.loop_stop, id); } };
    },
    volume(v) { call(OP.volume, +v); },
    tune(name, value, o) { return call(OP.tune, String(name), value, opts(o, "g.tune"), callerLine()); },
    metric(name, value) { call(OP.metric, String(name), +value); },
    bot(x) { if (typeof x === "function") botFn = x; else call(OP.bot, N(x)); },
    get input() { return call(OP.input); },
    key(name) { return call(OP.key, String(name), false); },
    pressed(name) { return call(OP.key, String(name), true); },
    rand(a, b) { if (a === undefined) return rand(); if (b === undefined) return rand() * a; return a + rand() * (b - a); },
    randInt(a, b) { if (b === undefined) { b = a; a = 0; } return Math.floor(a + rand() * (b - a + 1)); },
    pick(arr) { return arr.length ? arr[Math.floor(rand() * arr.length)] : undefined; },
    chance(p) { return rand() < p; },
    shuffle(arr) { for (let i = arr.length - 1; i > 0; i--) { const j = Math.floor(rand() * (i + 1)); const t = arr[i]; arr[i] = arr[j]; arr[j] = t; } return arr; },
    ray(from, dir, max, ignore) {
      const r = call(OP.ray, V(from, "g.ray(from)"), V(dir, "g.ray(dir)"), max === undefined ? 100 : +max, ignore instanceof Entity ? ignore.id : null);
      if (!r) return null;
      r.entity = E(r.entity);
      return r;
    },
    shoot(from, vel, o) { return E(call(OP.shoot, V(from, "g.shoot(from)"), V(vel, "g.shoot(velocity)"), opts(o, "g.shoot"))); },
    light(pos, o) { return E(call(OP.light, V(pos, "g.light(pos)"), N(o === undefined ? {} : o))); },
    log(...a) { call(OP.log, "log", a.map((x) => (typeof x === "string" ? x : describe(x))).join(" ")); },
    names(kind) { return call(OP.names, String(kind)); },
    vec(x, y, z) { return [+x || 0, +y || 0, +z || 0]; },
    add(a, b) { a = V(a); b = V(b); return [a[0] + b[0], a[1] + b[1], a[2] + b[2]]; },
    sub(a, b) { a = V(a); b = V(b); return [a[0] - b[0], a[1] - b[1], a[2] - b[2]]; },
    mul(a, s) { a = V(a); return [a[0] * s, a[1] * s, a[2] * s]; },
    scale(a, s) { return g.mul(a, s); },
    len(a) { a = V(a); return Math.hypot(a[0], a[1], a[2]); },
    length(a) { return g.len(a); },
    dist(a, b) { a = V(a); b = V(b); return Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]); },
    distXZ(a, b) { a = V(a); b = V(b); return Math.hypot(a[0] - b[0], a[2] - b[2]); },
    norm(a) { a = V(a); const l = Math.hypot(a[0], a[1], a[2]) || 1; return [a[0] / l, a[1] / l, a[2] / l]; },
    normalize(a) { return g.norm(a); },
    dir(a, b) { return g.norm(g.sub(b, a)); },
    lerp(a, b, t) {
      if (typeof a === "number") return a + (b - a) * t;
      a = V(a); b = V(b); return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
    },
    dot(a, b) { a = V(a); b = V(b); return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]; },
    cross(a, b) { a = V(a); b = V(b); return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]; },
    clamp(v, lo, hi) { return Math.max(lo, Math.min(hi, v)); },
    angle(a, b) { const d = g.sub(b, a); return Math.atan2(d[0], d[2]) * 180 / Math.PI; },
    deg(r) { return r * 180 / Math.PI; },
    rad(d) { return d * Math.PI / 180; },
  };
  const G_API = Object.keys(Object.getOwnPropertyDescriptors(g));
  Object.setPrototypeOf(g, guard("g", () => G_API));

  globalThis.g = g;
  globalThis.Entity = Entity;
  const con = { log: g.log, info: g.log, warn: (...a) => call(OP.log, "warn", a.map((x) => (typeof x === "string" ? x : describe(x))).join(" ")), error: (...a) => call(OP.log, "error", a.map((x) => (typeof x === "string" ? x : describe(x))).join(" ")), debug: g.log };
  if (globalThis.__ps_host === "native" || typeof globalThis.console === "undefined") globalThis.console = con;
  if (typeof globalThis.print === "undefined") globalThis.print = g.log;

  globalThis.__ps_tick = function () {
    const r = call(OP.begin);
    const run = r[0] === 1;
    const dt = r[1];
    let err = null;
    try {
      for (let i = 3; i + 3 < r.length; i += 4) {
        const fn = H.get(r[i]);
        if (fn) fn(r[i + 1], r[i + 2], r[i + 3]);
      }
      if (run) {
        if (jsTweens.length) stepJsTweens(dt);
        for (let i = 0; i < updates.length; i++) updates[i](dt);
      }
    } catch (e) {
      err = e;
    }
    call(OP.end);
    tickCount++;
    if ((tickCount & 255) === 0) {
      for (const id of Array.from(ents.keys())) if (!call(OP.alive, id)) ents.delete(id);
    }
    if (err) throw err;
  };

  globalThis.__playsetTick = function () { globalThis.__ps_tick(); };

  globalThis.__ps_bot = function () {
    if (!botFn) return null;
    const p = g.player;
    const obs = { player: p, time: g.time, score: g.score, state: g.state };
    const r = botFn(obs);
    if (!r || typeof r !== "object") return null;
    const mv = r.move ? V(r.move.length === 2 ? [r.move[0], 0, r.move[1]] : r.move) : [0, 0, 0];
    return { move: [mv[0], mv[2]], jump: !!r.jump, fire: !!r.fire, action: !!r.action, alt: !!r.alt, aim: r.aim ? [+r.aim[0], +r.aim[1]] : null, keys: Array.isArray(r.keys) ? r.keys.map(String) : [] };
  };
  globalThis.__ps_has_bot = function () { return botFn !== null; };
})();
