use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Instant, SystemTime};

use playset_render::{RenderOptions, Renderer};
use playset_scene::Input;
use playset_script::{Game, LoadOptions};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

const STEP: f64 = 1.0 / 60.0;

struct Opts {
    path: PathBuf,
    seed: u64,
    frames: Option<u64>,
    shot: Option<PathBuf>,
    width: u32,
    height: u32,
    mute: bool,
    title: bool,
}

struct App {
    o: Opts,
    game: Game,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    held: HashSet<KeyCode>,
    pointer: Option<[f32; 2]>,
    lmb: bool,
    rmb: bool,
    size: (u32, u32),
    last: Instant,
    acc: f64,
    mtime: Option<SystemTime>,
    last_poll: Instant,
    steps: u64,
    shots: u32,
    want_shot: bool,
    #[cfg(feature = "audio-device")]
    audio: Option<playset_audio::device::AudioOut>,
}

fn mtime(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

fn key_name(k: KeyCode) -> Option<String> {
    use KeyCode::*;
    let s = match k {
        Space => "space",
        Enter | NumpadEnter => "enter",
        Escape => "escape",
        Tab => "tab",
        Backspace => "backspace",
        ShiftLeft | ShiftRight => "shift",
        ControlLeft | ControlRight => "control",
        AltLeft | AltRight => "alt",
        ArrowUp => "arrowup",
        ArrowDown => "arrowdown",
        ArrowLeft => "arrowleft",
        ArrowRight => "arrowright",
        _ => {
            let d = format!("{k:?}");
            if let Some(c) = d.strip_prefix("Key") {
                return Some(c.to_ascii_lowercase());
            }
            if let Some(c) = d.strip_prefix("Digit") {
                return Some(c.to_string());
            }
            if d.starts_with('F') && d[1..].chars().all(|c| c.is_ascii_digit()) {
                return Some(d.to_ascii_lowercase());
            }
            return None;
        }
    };
    Some(s.to_string())
}

impl App {
    fn input(&self) -> Input {
        let h = |k: &[KeyCode]| k.iter().any(|c| self.held.contains(c));
        let mut m = [0.0f32; 2];
        if h(&[KeyCode::KeyW, KeyCode::ArrowUp]) {
            m[1] += 1.0;
        }
        if h(&[KeyCode::KeyS, KeyCode::ArrowDown]) {
            m[1] -= 1.0;
        }
        if h(&[KeyCode::KeyA, KeyCode::ArrowLeft]) {
            m[0] -= 1.0;
        }
        if h(&[KeyCode::KeyD, KeyCode::ArrowRight]) {
            m[0] += 1.0;
        }
        let len = (m[0] * m[0] + m[1] * m[1]).sqrt();
        if len > 1.0 {
            m = [m[0] / len, m[1] / len];
        }
        let mut aim = [0.0f32; 2];
        let mut aim_active = false;
        if let Some(p) = self.pointer {
            let (w, hh) = (self.size.0.max(1) as f32, self.size.1.max(1) as f32);
            let d = [(p[0] - 0.5) * w / hh, 0.5 - p[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
            if l > 1e-3 {
                aim = [d[0] / l, d[1] / l];
                aim_active = true;
            }
        }
        Input {
            move_dir: m,
            aim,
            aim_active,
            jump: h(&[KeyCode::Space]),
            fire: self.lmb || h(&[KeyCode::KeyJ, KeyCode::ControlLeft]),
            action: h(&[KeyCode::KeyE, KeyCode::KeyF]) || self.rmb,
            alt: h(&[KeyCode::ShiftLeft, KeyCode::ShiftRight]),
            pause: h(&[KeyCode::Escape, KeyCode::KeyP]),
            pointer: self.pointer,
            pointer_down: self.lmb,
            keys: self.held.iter().filter_map(|k| key_name(*k)).collect(),
        }
    }

    fn tick(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f64().min(0.25);
        self.last = now;
        if now.duration_since(self.last_poll).as_secs_f64() > 0.4 {
            self.last_poll = now;
            let m = mtime(&self.o.path);
            if m.is_some() && m != self.mtime {
                self.mtime = m;
                match self.game.reload_from_disk() {
                    Ok(()) => eprintln!("reloaded {}", self.o.path.display()),
                    Err(e) => eprintln!("{e}"),
                }
            }
        }
        self.acc += if self.o.frames.is_some() { STEP } else { dt };
        let mut n = 0;
        while self.acc >= STEP && n < 5 {
            self.acc -= STEP;
            n += 1;
            let inp = self.input();
            if let Err(e) = self.game.step(&inp) {
                if self.steps % 600 == 0 {
                    eprintln!("{e}");
                }
            }
            self.steps += 1;
            for l in self.game.take_logs() {
                println!("{l}");
            }
        }
        if n == 5 {
            self.acc = 0.0;
        }
        #[cfg(feature = "audio-device")]
        {
            let cmds = self.game.take_audio();
            if let Some(a) = self.audio.as_mut() {
                a.send_all(cmds);
            }
        }
        #[cfg(not(feature = "audio-device"))]
        let _ = self.game.take_audio();
        let Some(r) = self.renderer.as_mut() else { return };
        for (id, m) in self.game.take_new_meshes() {
            r.upload_mesh(id, &m);
        }
        let frame = self.game.frame();
        r.render(&frame);
        let done = self.o.frames.is_some_and(|f| self.steps >= f);
        if self.want_shot || (done && self.o.shot.is_some()) {
            self.want_shot = false;
            let img = r.capture();
            let path = match (&self.o.shot, done) {
                (Some(p), true) => p.clone(),
                _ => {
                    self.shots += 1;
                    let stem = self.o.path.file_stem().and_then(|s| s.to_str()).unwrap_or("game");
                    PathBuf::from(format!("{stem}-shot-{}.png", self.shots))
                }
            };
            match save_png(&path, self.size.0, self.size.1, &img) {
                Ok(()) => println!("screenshot {}", path.display()),
                Err(e) => eprintln!("screenshot failed: {e}"),
            }
        }
        if done {
            let st = self.game.status();
            println!("{} steps, state {:?}, score {}, time {:.1}", self.steps, st.state, st.score, st.time);
            el.exit();
        }
    }
}

fn save_png(path: &Path, w: u32, h: u32, rgba: &[u8]) -> Result<(), String> {
    let f = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut wr = enc.write_header().map_err(|e| e.to_string())?;
    wr.write_image_data(rgba).map_err(|e| e.to_string())
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let title = format!("{} - playset", self.game.title());
        let attrs = Window::default_attributes().with_title(title).with_inner_size(LogicalSize::new(self.o.width as f64, self.o.height as f64));
        let win = match el.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                eprintln!("cannot open a window: {e}");
                el.exit();
                return;
            }
        };
        let s = win.inner_size();
        self.size = (s.width.max(1), s.height.max(1));
        match pollster::block_on(Renderer::new_window(win.clone(), self.size.0, self.size.1, RenderOptions::default())) {
            Ok(mut r) => {
                for (id, m) in self.game.all_meshes() {
                    r.upload_mesh(id, &m);
                }
                let _ = self.game.take_new_meshes();
                eprintln!("renderer: {}", r.backend_name());
                self.renderer = Some(r);
            }
            Err(e) => {
                eprintln!("cannot start the renderer: {e}");
                el.exit();
                return;
            }
        }
        self.game.set_viewport(self.size.0 as f32, self.size.1 as f32);
        self.window = Some(win);
        self.last = Instant::now();
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(s) => {
                self.size = (s.width.max(1), s.height.max(1));
                if let Some(r) = self.renderer.as_mut() {
                    r.resize(self.size.0, self.size.1);
                }
                self.game.set_viewport(self.size.0 as f32, self.size.1 as f32);
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(c) = event.physical_key {
                    match event.state {
                        ElementState::Pressed => {
                            if c == KeyCode::F12 && !event.repeat {
                                self.want_shot = true;
                            } else if c == KeyCode::F5 && !event.repeat {
                                if let Err(e) = self.game.reload_from_disk() {
                                    eprintln!("{e}");
                                }
                            }
                            self.held.insert(c);
                        }
                        ElementState::Released => {
                            self.held.remove(&c);
                        }
                    }
                }
            }
            WindowEvent::Focused(false) => {
                self.held.clear();
                self.lmb = false;
                self.rmb = false;
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.pointer = Some([position.x as f32 / self.size.0 as f32, position.y as f32 / self.size.1 as f32]);
            }
            WindowEvent::CursorLeft { .. } => self.pointer = None,
            WindowEvent::MouseInput { state, button, .. } => {
                let down = state == ElementState::Pressed;
                match button {
                    MouseButton::Left => self.lmb = down,
                    MouseButton::Right => self.rmb = down,
                    _ => {}
                }
            }
            WindowEvent::RedrawRequested => self.tick(el),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _el: &ActiveEventLoop) {
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }
}

fn usage() -> ! {
    eprintln!("usage: playset run <game.js> [--seed N] [--size WxH] [--frames N --shot out.png] [--title] [--mute]");
    std::process::exit(2);
}

pub fn main(args: &[String]) {
    let mut path = None;
    let mut o = Opts { path: PathBuf::new(), seed: 1, frames: None, shot: None, width: 1280, height: 720, mute: false, title: false };
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let mut next = || {
            i += 1;
            args.get(i).cloned().unwrap_or_else(|| usage())
        };
        match a {
            "--seed" => o.seed = next().parse().unwrap_or_else(|_| usage()),
            "--frames" => o.frames = Some(next().parse().unwrap_or_else(|_| usage())),
            "--shot" => o.shot = Some(PathBuf::from(next())),
            "--size" => {
                let s = next();
                let (w, h) = s.split_once('x').unwrap_or_else(|| usage());
                o.width = w.parse().unwrap_or_else(|_| usage());
                o.height = h.parse().unwrap_or_else(|_| usage());
            }
            "--mute" => o.mute = true,
            "--title" => o.title = true,
            "-h" | "--help" => usage(),
            _ if path.is_none() => path = Some(PathBuf::from(a)),
            _ => usage(),
        }
        i += 1;
    }
    let Some(mut p) = path else { usage() };
    if p.is_dir() {
        p = p.join("game.js");
    }
    o.path = p;
    let lo = LoadOptions { seed: o.seed, skip_title: !o.title && o.frames.is_some(), ..LoadOptions::default() };
    let game = Game::load_path_lenient(&o.path, &lo);
    if let Some(e) = game.error() {
        eprintln!("{e}");
    }
    let el = match EventLoop::new() {
        Ok(el) => el,
        Err(e) => {
            eprintln!("cannot open a window: {e}. `playset run` needs a display; use `playset shot` or `playset playtest` headless.");
            std::process::exit(1);
        }
    };
    el.set_control_flow(ControlFlow::Poll);
    #[cfg(feature = "audio-device")]
    let audio = if o.mute || o.frames.is_some() {
        None
    } else {
        match playset_audio::device::AudioOut::open_seeded(o.seed) {
            Ok(a) => Some(a),
            Err(e) => {
                eprintln!("no audio: {e}");
                None
            }
        }
    };
    let mt = mtime(&o.path);
    let mut app = App {
        o,
        game,
        window: None,
        renderer: None,
        held: HashSet::new(),
        pointer: None,
        lmb: false,
        rmb: false,
        size: (1280, 720),
        last: Instant::now(),
        acc: 0.0,
        mtime: mt,
        last_poll: Instant::now(),
        steps: 0,
        shots: 0,
        want_shot: false,
        #[cfg(feature = "audio-device")]
        audio,
    };
    if let Err(e) = el.run_app(&mut app) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
