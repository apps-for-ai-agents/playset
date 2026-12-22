use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use playset_core::{ops, Core, CoreOptions, EntityObs, GameEvent, Observation, Status, TrackInfo, Tunable, Val, Warning};
use playset_scene::{AudioCmd, Frame, Input, MeshData, MeshId};
use rquickjs::function::Rest;
use rquickjs::{Array, Context, Ctx, Exception, Function, Object, Runtime, Type, Value};
use serde::{Deserialize, Serialize};

pub use playset_core;
pub use playset_core::ControllerState;

pub const PRELUDE: &str = include_str!("../js/prelude.js");

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ScriptError {
    pub message: String,
    pub file: String,
    pub line: Option<u32>,
    pub column: Option<u32>,
    pub stack: String,
    pub hint: Option<String>,
    pub source_line: Option<String>,
}

impl fmt::Display for ScriptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.line, self.column) {
            (Some(l), Some(c)) => write!(f, "{}:{}:{}: {}", self.file, l, c, self.message)?,
            (Some(l), None) => write!(f, "{}:{}: {}", self.file, l, self.message)?,
            _ => write!(f, "{}: {}", self.file, self.message)?,
        }
        if let Some(src) = &self.source_line {
            write!(f, "\n    {}", src.trim())?;
        }
        if let Some(h) = &self.hint {
            write!(f, "\n  hint: {h}")?;
        }
        Ok(())
    }
}

impl std::error::Error for ScriptError {}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LoadOptions {
    pub seed: u64,
    pub tunables: BTreeMap<String, f64>,
    pub overrides: BTreeMap<String, f64>,
    pub skip_title: bool,
    pub file_name: String,
    pub step_budget_ms: u64,
    pub load_budget_ms: u64,
}

impl Default for LoadOptions {
    fn default() -> Self {
        LoadOptions { seed: 1, tunables: BTreeMap::new(), overrides: BTreeMap::new(), skip_title: false, file_name: "game.js".into(), step_budget_ms: 2000, load_budget_ms: 5000 }
    }
}

pub struct Game {
    rt: Runtime,
    ctx: Context,
    core: Rc<RefCell<Core>>,
    deadline: Rc<Cell<Option<Instant>>>,
    interrupted: Rc<Cell<bool>>,
    source: String,
    opts: LoadOptions,
    path: Option<PathBuf>,
    restarts: u32,
    error: Option<ScriptError>,
}

fn to_val(v: &Value<'_>, depth: u32) -> Val {
    if depth > 16 {
        return Val::Nil;
    }
    match v.type_of() {
        Type::Bool => Val::Bool(v.as_bool().unwrap_or(false)),
        Type::Int => Val::Num(v.as_int().unwrap_or(0) as f64),
        Type::Float => Val::Num(v.as_float().unwrap_or(0.0)),
        Type::String => Val::Str(v.as_string().and_then(|s| s.to_string().ok()).unwrap_or_default()),
        Type::Array => {
            let Some(a) = v.as_array() else { return Val::Nil };
            let mut out = Vec::with_capacity(a.len());
            for i in 0..a.len() {
                out.push(a.get::<Value>(i).map(|x| to_val(&x, depth + 1)).unwrap_or(Val::Nil));
            }
            Val::List(out)
        }
        Type::Object | Type::Exception => {
            let Some(o) = v.as_object() else { return Val::Nil };
            let mut out = Vec::new();
            for (k, x) in o.props::<String, Value>().flatten() {
                if x.is_function() {
                    continue;
                }
                out.push((k, to_val(&x, depth + 1)));
            }
            Val::Map(out)
        }
        _ => Val::Nil,
    }
}

fn from_val<'js>(ctx: &Ctx<'js>, v: &Val) -> rquickjs::Result<Value<'js>> {
    Ok(match v {
        Val::Nil => Value::new_null(ctx.clone()),
        Val::Bool(b) => Value::new_bool(ctx.clone(), *b),
        Val::Num(n) => Value::new_number(ctx.clone(), *n),
        Val::Str(s) => rquickjs::String::from_str(ctx.clone(), s)?.into_value(),
        Val::List(l) => {
            let a = Array::new(ctx.clone())?;
            for (i, x) in l.iter().enumerate() {
                a.set(i, from_val(ctx, x)?)?;
            }
            a.into_value()
        }
        Val::Map(m) => {
            let o = Object::new(ctx.clone())?;
            for (k, x) in m {
                o.set(k.as_str(), from_val(ctx, x)?)?;
            }
            o.into_value()
        }
    })
}

fn find_loc(stack: &str, file: &str) -> Option<(u32, Option<u32>)> {
    let pat = format!("{file}:");
    let mut rest = stack;
    while let Some(i) = rest.find(&pat) {
        let after = &rest[i + pat.len()..];
        let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(line) = digits.parse::<u32>() {
            let after2 = &after[digits.len()..];
            let col = after2.strip_prefix(':').map(|s| s.chars().take_while(|c| c.is_ascii_digit()).collect::<String>()).and_then(|d| d.parse().ok());
            return Some((line, col));
        }
        rest = &rest[i + pat.len()..];
    }
    None
}

const G_NAMES: &[&str] = &[
    "title", "goal", "world", "rules", "hud", "track", "laps", "spawn", "model", "find", "all", "near", "nearest", "count", "player", "camera", "ui", "onUpdate", "after", "every",
    "onTouch", "onLeave", "onDeath", "onHit", "onKey", "onKeyUp", "onClick", "onStart", "onWin", "onLose", "onLap", "off", "countdown", "score", "lives", "health", "time", "dt",
    "win", "lose", "restart", "shake", "hitstop", "slowmo", "flash", "fx", "banner", "popup", "tween", "sfx", "music", "stopMusic", "loop", "volume", "tune", "metric", "bot",
    "input", "key", "pressed", "rand", "randInt", "pick", "chance", "ray", "shoot", "light", "log", "dist", "dir", "add", "sub", "mul", "norm", "lerp",
];

fn hint_for(message: &str) -> Option<String> {
    let m = message;
    if m.contains("interrupted") {
        return Some("the script ran too long in one step. Look for a loop that never ends (while/for without an exit); per-frame work belongs in g.onUpdate.".into());
    }
    if let Some(name) = m.strip_suffix(" is not defined").map(|s| s.trim_start_matches("ReferenceError: ").trim().to_string()) {
        if let Some(s) = playset_core::val::closest(&name, G_NAMES.iter().copied()) {
            return Some(format!("'{name}' is not a global. The engine API lives on g: use g.{s}."));
        }
        return Some(format!("'{name}' is used before it is declared. Declare it with let/const above this line (top-level code runs top to bottom)."));
    }
    if m.contains("cannot read property") || m.contains("cannot read properties") || m.contains("of undefined") || m.contains("of null") {
        return Some("a value is null or undefined here. g.find(tag) returns null when nothing has that tag (yet), and destroyed entities stop working; check before use.".into());
    }
    if m.contains("not a function") {
        return Some("you called something that is not a function. Check the name against AGENTS.md (for example g.onUpdate, e.onTouch, g.after).".into());
    }
    if m.contains("SyntaxError") || m.contains("expecting") || m.contains("unexpected token") {
        return Some("syntax error: check brackets, braces, commas and quotes near this line.".into());
    }
    if m.contains("destroyed") {
        return Some("keep entities you destroy out of later code, or check e.alive first.".into());
    }
    None
}

fn make_error(ctx: &Ctx<'_>, err: rquickjs::Error, file: &str, source: &str, interrupted: bool) -> ScriptError {
    let mut message = err.to_string();
    let mut stack = String::new();
    if let rquickjs::Error::Exception = err {
        let v = ctx.catch();
        if let Some(obj) = v.as_object() {
            if let Some(ex) = Exception::from_object(obj.clone()) {
                let name: String = obj.get::<_, String>("name").unwrap_or_else(|_| "Error".into());
                let msg = ex.message().unwrap_or_default();
                message = if name == "Error" { msg } else { format!("{name}: {msg}") };
                stack = ex.stack().unwrap_or_default();
            } else {
                message = format!("{:?}", to_val(&v, 0).to_json());
            }
        } else if let Some(s) = v.as_string() {
            message = s.to_string().unwrap_or_default();
        } else {
            message = format!("thrown value {}", to_val(&v, 0).to_json());
        }
    }
    if interrupted {
        message = format!("{file} took too long in one step and was stopped (endless loop?)");
    }
    let loc = find_loc(&stack, file).or_else(|| find_loc(&message, file));
    let (line, column) = match loc {
        Some((l, c)) => (Some(l), c),
        None => (None, None),
    };
    let source_line = line.and_then(|l| source.lines().nth(l.saturating_sub(1) as usize)).map(|s| s.to_string());
    let hint = if interrupted { hint_for("interrupted") } else { hint_for(&message) };
    let message = message.replace("\n", " ");
    ScriptError { message, file: file.to_string(), line, column, stack, hint, source_line }
}

fn make_dispatch(core: Rc<RefCell<Core>>) -> impl for<'js> Fn(Ctx<'js>, f64, Rest<Value<'js>>) -> rquickjs::Result<Value<'js>> {
    move |ctx, id, args| {
        let vals: Vec<Val> = args.0.iter().map(|v| to_val(v, 0)).collect();
        let r = {
            let mut c = core.borrow_mut();
            ops::call(&mut c, id as u32, &vals)
        };
        match r {
            Ok(v) => from_val(&ctx, &v),
            Err(msg) => Err(Exception::throw_message(&ctx, &msg)),
        }
    }
}

impl Game {
    pub fn load(source: &str, seed: u64) -> Result<Game, ScriptError> {
        Game::load_with(source, &LoadOptions { seed, ..LoadOptions::default() })
    }

    pub fn load_path(path: &Path, opts: &LoadOptions) -> Result<Game, ScriptError> {
        let source = std::fs::read_to_string(path).map_err(|e| ScriptError { message: format!("cannot read {}: {e}", path.display()), file: path.display().to_string(), ..ScriptError::default() })?;
        let mut o = opts.clone();
        if o.file_name == "game.js" {
            if let Some(n) = path.file_name().and_then(|n| n.to_str()) {
                o.file_name = n.to_string();
            }
        }
        let mut g = Game::load_with(&source, &o)?;
        g.path = Some(path.to_path_buf());
        Ok(g)
    }

    pub fn load_path_lenient(path: &Path, opts: &LoadOptions) -> Game {
        match Game::load_path(path, opts) {
            Ok(g) => g,
            Err(e) => {
                let mut o = opts.clone();
                if let Some(n) = path.file_name().and_then(|n| n.to_str()) {
                    o.file_name = n.to_string();
                }
                let mut g = Game::load_with("", &o).expect("empty game always loads");
                g.path = Some(path.to_path_buf());
                g.source = std::fs::read_to_string(path).unwrap_or_default();
                g.core.borrow_mut().error_text = Some(e.to_string());
                g.error = Some(e);
                g
            }
        }
    }

    pub fn load_with(source: &str, opts: &LoadOptions) -> Result<Game, ScriptError> {
        let core = Core::with_options(&CoreOptions { seed: opts.seed, tunables: opts.tunables.clone(), overrides: opts.overrides.clone(), skip_title: opts.skip_title });
        Game::boot(source, opts, core, 0)
    }

    fn boot(source: &str, opts: &LoadOptions, core: Core, restarts: u32) -> Result<Game, ScriptError> {
        let rt = Runtime::new().map_err(|e| ScriptError { message: format!("cannot start QuickJS: {e}"), file: opts.file_name.clone(), ..ScriptError::default() })?;
        rt.set_memory_limit(512 * 1024 * 1024);
        rt.set_max_stack_size(4 * 1024 * 1024);
        let ctx = Context::full(&rt).map_err(|e| ScriptError { message: format!("cannot start QuickJS: {e}"), file: opts.file_name.clone(), ..ScriptError::default() })?;
        let deadline: Rc<Cell<Option<Instant>>> = Rc::new(Cell::new(None));
        let interrupted = Rc::new(Cell::new(false));
        {
            let d = deadline.clone();
            let flag = interrupted.clone();
            let mut n = 0u32;
            rt.set_interrupt_handler(Some(Box::new(move || {
                n = n.wrapping_add(1);
                if n % 16 != 0 {
                    return false;
                }
                match d.get() {
                    Some(t) if Instant::now() > t => {
                        flag.set(true);
                        true
                    }
                    _ => false,
                }
            })));
        }
        let core = Rc::new(RefCell::new(core));
        core.borrow_mut().status.restarts = restarts;
        let mut game = Game { rt, ctx, core, deadline, interrupted, source: source.to_string(), opts: opts.clone(), path: None, restarts, error: None };
        game.install()?;
        game.run_source(PRELUDE, "prelude.js", game.opts.load_budget_ms)?;
        let src = game.source.clone();
        let file = game.opts.file_name.clone();
        game.run_source(&src, &file, game.opts.load_budget_ms)?;
        Ok(game)
    }

    fn install(&mut self) -> Result<(), ScriptError> {
        let core = self.core.clone();
        let file = self.opts.file_name.clone();
        let res: rquickjs::Result<()> = self.ctx.with(|ctx| {
            let globals = ctx.globals();
            let f = Function::new(ctx.clone(), make_dispatch(core))?;
            globals.set("__ps", f)?;
            let names = Array::new(ctx.clone())?;
            for (i, n) in ops::op_names().iter().enumerate() {
                names.set(i, *n)?;
            }
            globals.set("__ps_ops", names)?;
            globals.set("__ps_host", "native")?;
            globals.set("__ps_file", file.as_str())?;
            Ok(())
        });
        res.map_err(|e| ScriptError { message: format!("cannot install the op table: {e}"), file: self.opts.file_name.clone(), ..ScriptError::default() })
    }

    fn run_source(&mut self, src: &str, file: &str, budget_ms: u64) -> Result<(), ScriptError> {
        self.deadline.set(Some(Instant::now() + Duration::from_millis(budget_ms)));
        self.interrupted.set(false);
        let interrupted = self.interrupted.clone();
        let user_file = self.opts.file_name.clone();
        let user_src = self.source.clone();
        let r = self.ctx.with(|ctx| {
            let mut eo = rquickjs::context::EvalOptions::default();
            eo.global = true;
            eo.strict = false;
            eo.filename = Some(file.to_string());
            match ctx.eval_with_options::<(), _>(src, eo) {
                Ok(()) => Ok(()),
                Err(e) => {
                    let mut err = make_error(&ctx, e, &user_file, &user_src, interrupted.get());
                    if file != user_file && err.line.is_none() {
                        err.file = file.to_string();
                    }
                    Err(err)
                }
            }
        });
        self.deadline.set(None);
        if r.is_ok() {
            self.collect_warnings();
        }
        r
    }

    fn collect_warnings(&mut self) {}

    fn call_global(&mut self, name: &str) -> Result<Val, ScriptError> {
        self.deadline.set(Some(Instant::now() + Duration::from_millis(self.opts.step_budget_ms)));
        self.interrupted.set(false);
        let interrupted = self.interrupted.clone();
        let file = self.opts.file_name.clone();
        let src = self.source.clone();
        let r = self.ctx.with(|ctx| {
            let f: Function = match ctx.globals().get(name) {
                Ok(f) => f,
                Err(e) => return Err(make_error(&ctx, e, &file, &src, false)),
            };
            match f.call::<_, Value>(()) {
                Ok(v) => Ok(to_val(&v, 0)),
                Err(e) => Err(make_error(&ctx, e, &file, &src, interrupted.get())),
            }
        });
        self.deadline.set(None);
        r
    }

    pub fn step(&mut self, input: &Input) -> Result<(), ScriptError> {
        if let Some(e) = &self.error {
            let mut c = self.core.borrow_mut();
            c.set_input(input);
            if c.restart_requested() {
                drop(c);
                return self.restart();
            }
            return Err(e.clone());
        }
        self.core.borrow_mut().set_input(input);
        if let Err(e) = self.call_global("__ps_tick") {
            {
                let mut c = self.core.borrow_mut();
                c.end_step();
                c.error_text = Some(e.to_string());
            }
            self.error = Some(e.clone());
            return Err(e);
        }
        if self.core.borrow().restart_requested() {
            self.restart()?;
        }
        Ok(())
    }

    pub fn restart(&mut self) -> Result<(), ScriptError> {
        let mut o = self.opts.clone();
        o.skip_title = true;
        let mut core = Core::with_options(&CoreOptions { seed: o.seed, tunables: o.tunables.clone(), overrides: o.overrides.clone(), skip_title: true });
        {
            let mut old = self.core.borrow_mut();
            core.meshes = std::mem::take(&mut old.meshes);
            core.viewport = old.viewport;
            core.audio.push(AudioCmd::StopMusic);
        }
        let path = self.path.clone();
        let src = self.source.clone();
        let g = Game::boot(&src, &o, core, self.restarts + 1)?;
        let keep_skip = self.opts.skip_title;
        *self = g;
        self.opts.skip_title = keep_skip;
        self.path = path;
        Ok(())
    }

    pub fn reload(&mut self, source: &str) -> Result<(), ScriptError> {
        self.source = source.to_string();
        self.error = None;
        let r = self.restart();
        if let Err(e) = &r {
            self.error = Some(e.clone());
            self.core.borrow_mut().error_text = Some(e.to_string());
        }
        r
    }

    pub fn reload_from_disk(&mut self) -> Result<(), ScriptError> {
        let Some(p) = self.path.clone() else { return Ok(()) };
        let src = std::fs::read_to_string(&p).map_err(|e| ScriptError { message: format!("cannot read {}: {e}", p.display()), file: p.display().to_string(), ..ScriptError::default() })?;
        self.reload(&src)
    }

    pub fn error(&self) -> Option<&ScriptError> {
        self.error.as_ref()
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn frame(&self) -> Frame {
        self.core.borrow().frame()
    }

    pub fn status(&self) -> Status {
        self.core.borrow().status.clone()
    }

    pub fn observe(&self) -> Observation {
        self.core.borrow().observe()
    }

    pub fn entities(&self, tag: &str) -> Vec<EntityObs> {
        self.core.borrow().entities_with_tag(tag)
    }

    pub fn player(&self) -> Option<EntityObs> {
        let c = self.core.borrow();
        let id = c.player_id_any()?;
        c.store.get(id).map(|e| c.entity_obs(e))
    }

    pub fn controller_state(&self) -> Option<ControllerState> {
        let c = self.core.borrow();
        let id = c.player_id_any()?;
        c.store.get(id).filter(|e| e.ctrl.is_some()).map(|e| e.ctrl_state)
    }

    pub fn events(&self) -> Vec<GameEvent> {
        self.core.borrow().events.clone()
    }

    pub fn metrics(&self) -> BTreeMap<String, Vec<(f32, f64)>> {
        self.core.borrow().metrics.clone()
    }

    pub fn tunables(&self) -> Vec<Tunable> {
        self.core.borrow().tunables.clone()
    }

    pub fn goal_text(&self) -> Option<String> {
        self.core.borrow().goal.clone()
    }

    pub fn title(&self) -> String {
        self.core.borrow().title.clone()
    }

    pub fn warnings(&self) -> Vec<Warning> {
        self.core.borrow().warnings.clone()
    }

    pub fn logs(&self) -> Vec<String> {
        self.core.borrow().logs.clone()
    }

    pub fn take_logs(&mut self) -> Vec<String> {
        std::mem::take(&mut self.core.borrow_mut().logs)
    }

    pub fn bot_hints(&self) -> Option<serde_json::Value> {
        self.core.borrow().bot_hints.clone()
    }

    pub fn has_bot(&mut self) -> bool {
        matches!(self.call_global("__ps_has_bot"), Ok(Val::Bool(true)))
    }

    pub fn bot_input(&mut self) -> Option<Result<Input, ScriptError>> {
        if !self.has_bot() {
            return self.core.borrow().race_bot_input().map(Ok);
        }
        match self.call_global("__ps_bot") {
            Ok(Val::Nil) => Some(Ok(Input::default())),
            Ok(v) => {
                let mv = v.get("move").and_then(|m| m.list().map(|l| [l.first().and_then(Val::f32).unwrap_or(0.0), l.get(1).and_then(Val::f32).unwrap_or(0.0)])).unwrap_or([0.0, 0.0]);
                let aim = v.get("aim").and_then(|m| m.list().map(|l| [l.first().and_then(Val::f32).unwrap_or(0.0), l.get(1).and_then(Val::f32).unwrap_or(0.0)]));
                Some(Ok(Input {
                    move_dir: mv,
                    aim: aim.unwrap_or([0.0, 0.0]),
                    aim_active: aim.is_some(),
                    jump: v.get("jump").map(Val::truthy).unwrap_or(false),
                    fire: v.get("fire").map(Val::truthy).unwrap_or(false),
                    action: v.get("action").map(Val::truthy).unwrap_or(false),
                    alt: v.get("alt").map(Val::truthy).unwrap_or(false),
                    keys: v.get("keys").and_then(|k| k.list().map(|l| l.iter().filter_map(|x| x.str().map(|s| s.to_string())).collect())).unwrap_or_default(),
                    ..Input::default()
                }))
            }
            Err(e) => Some(Err(e)),
        }
    }

    pub fn track(&self) -> Option<TrackInfo> {
        self.core.borrow().track.clone()
    }

    pub fn set_viewport(&mut self, w: f32, h: f32) {
        self.core.borrow_mut().viewport = [w.max(1.0), h.max(1.0)];
    }

    pub fn input_for_world_dir(&self, dir: [f32; 3]) -> [f32; 2] {
        self.core.borrow().input_for_world_dir(dir)
    }

    pub fn take_new_meshes(&mut self) -> Vec<(MeshId, MeshData)> {
        self.core.borrow_mut().take_new_meshes()
    }

    pub fn all_meshes(&self) -> Vec<(MeshId, MeshData)> {
        self.core.borrow().all_meshes()
    }

    pub fn take_audio(&mut self) -> Vec<AudioCmd> {
        self.core.borrow_mut().take_audio()
    }

    pub fn restarts(&self) -> u32 {
        self.restarts
    }

    pub fn with_core<R>(&self, f: impl FnOnce(&Core) -> R) -> R {
        f(&self.core.borrow())
    }

    pub fn with_core_mut<R>(&mut self, f: impl FnOnce(&mut Core) -> R) -> R {
        f(&mut self.core.borrow_mut())
    }

    pub fn eval(&mut self, code: &str) -> Result<serde_json::Value, ScriptError> {
        self.deadline.set(Some(Instant::now() + Duration::from_millis(self.opts.step_budget_ms)));
        let file = self.opts.file_name.clone();
        let src = self.source.clone();
        let interrupted = self.interrupted.clone();
        let r = self.ctx.with(|ctx| {
            let mut eo = rquickjs::context::EvalOptions::default();
            eo.strict = false;
            eo.filename = Some("eval.js".into());
            match ctx.eval_with_options::<Value, _>(code, eo) {
                Ok(v) => Ok(to_val(&v, 0).to_json()),
                Err(e) => Err(make_error(&ctx, e, &file, &src, interrupted.get())),
            }
        });
        self.deadline.set(None);
        r
    }

    pub fn memory_bytes(&self) -> usize {
        self.rt.memory_usage().memory_used_size as usize
    }
}
