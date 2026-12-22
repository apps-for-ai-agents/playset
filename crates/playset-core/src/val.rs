use glam::{Quat, Vec3};
use playset_scene::parse_color;

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Val {
    #[default]
    Nil,
    Bool(bool),
    Num(f64),
    Str(String),
    List(Vec<Val>),
    Map(Vec<(String, Val)>),
}

impl From<f64> for Val {
    fn from(v: f64) -> Self {
        Val::Num(v)
    }
}
impl From<f32> for Val {
    fn from(v: f32) -> Self {
        Val::Num(v as f64)
    }
}
impl From<u32> for Val {
    fn from(v: u32) -> Self {
        Val::Num(v as f64)
    }
}
impl From<i32> for Val {
    fn from(v: i32) -> Self {
        Val::Num(v as f64)
    }
}
impl From<usize> for Val {
    fn from(v: usize) -> Self {
        Val::Num(v as f64)
    }
}
impl From<bool> for Val {
    fn from(v: bool) -> Self {
        Val::Bool(v)
    }
}
impl From<&str> for Val {
    fn from(v: &str) -> Self {
        Val::Str(v.to_string())
    }
}
impl From<String> for Val {
    fn from(v: String) -> Self {
        Val::Str(v)
    }
}
impl From<Vec3> for Val {
    fn from(v: Vec3) -> Self {
        Val::List(vec![Val::Num(v.x as f64), Val::Num(v.y as f64), Val::Num(v.z as f64)])
    }
}
impl From<[f32; 3]> for Val {
    fn from(v: [f32; 3]) -> Self {
        Val::from(Vec3::from(v))
    }
}
impl<T: Into<Val>> From<Option<T>> for Val {
    fn from(v: Option<T>) -> Self {
        match v {
            Some(v) => v.into(),
            None => Val::Nil,
        }
    }
}
impl<T: Into<Val>> From<Vec<T>> for Val {
    fn from(v: Vec<T>) -> Self {
        Val::List(v.into_iter().map(Into::into).collect())
    }
}

impl Val {
    pub fn map(pairs: Vec<(&str, Val)>) -> Val {
        Val::Map(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
    }
    pub fn is_nil(&self) -> bool {
        matches!(self, Val::Nil)
    }
    pub fn get(&self, key: &str) -> Option<&Val> {
        match self {
            Val::Map(m) => m.iter().find(|(k, _)| k == key).map(|(_, v)| v).filter(|v| !v.is_nil()),
            _ => None,
        }
    }
    pub fn num(&self) -> Option<f64> {
        match self {
            Val::Num(n) if n.is_finite() => Some(*n),
            Val::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
            Val::Str(s) => s.trim().parse().ok(),
            _ => None,
        }
    }
    pub fn f32(&self) -> Option<f32> {
        self.num().map(|n| n as f32)
    }
    pub fn str(&self) -> Option<&str> {
        match self {
            Val::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn truthy(&self) -> bool {
        match self {
            Val::Nil => false,
            Val::Bool(b) => *b,
            Val::Num(n) => *n != 0.0 && !n.is_nan(),
            Val::Str(s) => !s.is_empty(),
            _ => true,
        }
    }
    pub fn list(&self) -> Option<&[Val]> {
        match self {
            Val::List(l) => Some(l),
            _ => None,
        }
    }
    pub fn vec3(&self) -> Option<Vec3> {
        match self {
            Val::Num(n) => Some(Vec3::splat(*n as f32)),
            Val::List(l) => match l.len() {
                2 => Some(Vec3::new(l[0].f32()?, 0.0, l[1].f32()?)),
                3 | 4 => Some(Vec3::new(l[0].f32()?, l[1].f32()?, l[2].f32()?)),
                _ => None,
            },
            Val::Map(_) => Some(Vec3::new(
                self.get("x").and_then(Val::f32).unwrap_or(0.0),
                self.get("y").and_then(Val::f32).unwrap_or(0.0),
                self.get("z").and_then(Val::f32).unwrap_or(0.0),
            )),
            _ => None,
        }
    }
    pub fn color(&self) -> Option<[f32; 3]> {
        match self {
            Val::Str(s) => parse_color(s),
            Val::Num(n) => {
                let v = *n as u32;
                let s = format!("#{:06x}", v & 0xffffff);
                parse_color(&s)
            }
            Val::List(l) if l.len() >= 3 => {
                let mut c = [l[0].f32()?, l[1].f32()?, l[2].f32()?];
                if c.iter().any(|x| *x > 1.0) {
                    for x in c.iter_mut() {
                        *x /= 255.0;
                    }
                }
                Some(c.map(playset_scene::srgb_to_linear))
            }
            _ => None,
        }
    }
    pub fn to_json(&self) -> serde_json::Value {
        match self {
            Val::Nil => serde_json::Value::Null,
            Val::Bool(b) => serde_json::Value::Bool(*b),
            Val::Num(n) => serde_json::Number::from_f64(*n).map(serde_json::Value::Number).unwrap_or(serde_json::Value::Null),
            Val::Str(s) => serde_json::Value::String(s.clone()),
            Val::List(l) => serde_json::Value::Array(l.iter().map(Val::to_json).collect()),
            Val::Map(m) => serde_json::Value::Object(m.iter().map(|(k, v)| (k.clone(), v.to_json())).collect()),
        }
    }
    pub fn from_json(j: &serde_json::Value) -> Val {
        match j {
            serde_json::Value::Null => Val::Nil,
            serde_json::Value::Bool(b) => Val::Bool(*b),
            serde_json::Value::Number(n) => Val::Num(n.as_f64().unwrap_or(0.0)),
            serde_json::Value::String(s) => Val::Str(s.clone()),
            serde_json::Value::Array(a) => Val::List(a.iter().map(Val::from_json).collect()),
            serde_json::Value::Object(o) => Val::Map(o.iter().map(|(k, v)| (k.clone(), Val::from_json(v))).collect()),
        }
    }
    pub fn describe(&self) -> String {
        match self {
            Val::Nil => "nothing (undefined)".into(),
            Val::Bool(b) => format!("{b}"),
            Val::Num(n) => format!("{n}"),
            Val::Str(s) => format!("\"{s}\""),
            Val::List(l) => format!("an array of {}", l.len()),
            Val::Map(_) => "an object".into(),
        }
    }
}

pub fn yaw_quat(deg: f32) -> Quat {
    Quat::from_rotation_y(deg.to_radians())
}

pub fn rot_from_val(v: &Val) -> Option<Quat> {
    match v {
        Val::Num(n) => Some(yaw_quat(*n as f32)),
        Val::List(l) if l.len() == 4 => Some(Quat::from_xyzw(l[0].f32()?, l[1].f32()?, l[2].f32()?, l[3].f32()?).normalize()),
        Val::List(_) | Val::Map(_) => {
            let e = v.vec3()?;
            Some(Quat::from_euler(glam::EulerRot::YXZ, e.y.to_radians(), e.x.to_radians(), e.z.to_radians()))
        }
        _ => None,
    }
}

pub fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.to_lowercase().chars().collect();
    let b: Vec<char> = b.to_lowercase().chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0; b.len() + 1];
    for i in 1..=a.len() {
        cur[0] = i;
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                cur[j] = cur[j].min(prev[j - 1]);
            }
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}

pub fn closest<'a, I: IntoIterator<Item = &'a str>>(name: &str, options: I) -> Option<&'a str> {
    let n = name.to_lowercase().replace(['_', '-', ' '], "");
    let mut best: Option<(&str, usize)> = None;
    for o in options {
        let on = o.to_lowercase().replace(['_', '-', ' '], "");
        let d = if on == n {
            0
        } else if on.contains(&n) || n.contains(&on) {
            1
        } else {
            edit_distance(&n, &on)
        };
        let limit = (n.len().max(3) / 3).max(2);
        if d <= limit && best.map(|(_, bd)| d < bd).unwrap_or(true) {
            best = Some((o, d));
        }
    }
    best.map(|(o, _)| o)
}

pub fn did_you_mean<'a, I: IntoIterator<Item = &'a str>>(name: &str, options: I) -> String {
    match closest(name, options) {
        Some(s) => format!(" Did you mean \"{s}\"?"),
        None => String::new(),
    }
}

pub struct Opts<'a> {
    pairs: &'a [(String, Val)],
    used: Vec<bool>,
    pub what: &'static str,
    empty: bool,
}

static EMPTY: Vec<(String, Val)> = Vec::new();

impl<'a> Opts<'a> {
    pub fn new(v: &'a Val, what: &'static str) -> Result<Opts<'a>, String> {
        match v {
            Val::Map(m) => Ok(Opts { pairs: m, used: vec![false; m.len()], what, empty: false }),
            Val::Nil => Ok(Opts { pairs: &EMPTY, used: Vec::new(), what, empty: true }),
            other => Err(format!("{what} expects an options object like {{ at: [0, 1, 0] }}, got {}.", other.describe())),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.empty || self.pairs.is_empty()
    }
    pub fn take(&mut self, names: &[&str]) -> Option<&'a Val> {
        let mut found = None;
        for (i, (k, v)) in self.pairs.iter().enumerate() {
            if names.iter().any(|n| n == k) {
                self.used[i] = true;
                if !v.is_nil() && found.is_none() {
                    found = Some(v);
                }
            }
        }
        found
    }
    pub fn has(&self, names: &[&str]) -> bool {
        self.pairs.iter().any(|(k, v)| names.iter().any(|n| n == k) && !v.is_nil())
    }
    pub fn num(&mut self, names: &[&str]) -> Result<Option<f32>, String> {
        match self.take(names) {
            None => Ok(None),
            Some(v) => v.f32().map(Some).ok_or_else(|| format!("{}: '{}' must be a number, got {}.", self.what, names[0], v.describe())),
        }
    }
    pub fn num_or(&mut self, names: &[&str], d: f32) -> Result<f32, String> {
        Ok(self.num(names)?.unwrap_or(d))
    }
    pub fn vec3(&mut self, names: &[&str]) -> Result<Option<Vec3>, String> {
        match self.take(names) {
            None => Ok(None),
            Some(v) => v.vec3().map(Some).ok_or_else(|| format!("{}: '{}' must be [x, y, z] in metres, got {}.", self.what, names[0], v.describe())),
        }
    }
    pub fn color(&mut self, names: &[&str]) -> Result<Option<[f32; 3]>, String> {
        match self.take(names) {
            None => Ok(None),
            Some(v) => v.color().map(Some).ok_or_else(|| {
                let hint = v.str().map(|s| did_you_mean(s, playset_scene::presets::NAMED_COLORS.iter().map(|(n, _)| *n))).unwrap_or_default();
                format!("{}: '{}' must be a colour name like \"crimson\" or hex like \"#ff8800\", got {}.{hint}", self.what, names[0], v.describe())
            }),
        }
    }
    pub fn str(&mut self, names: &[&str]) -> Result<Option<&'a str>, String> {
        match self.take(names) {
            None => Ok(None),
            Some(Val::Str(s)) => Ok(Some(s.as_str())),
            Some(v) => Err(format!("{}: '{}' must be a string, got {}.", self.what, names[0], v.describe())),
        }
    }
    pub fn bool(&mut self, names: &[&str]) -> Option<bool> {
        self.take(names).map(Val::truthy)
    }
    pub fn finish(&self, known: &[&str]) -> Result<(), String> {
        for (i, (k, _)) in self.pairs.iter().enumerate() {
            if !self.used[i] {
                let hint = did_you_mean(k, known.iter().copied());
                return Err(format!("{}: unknown option '{}'.{} Known options: {}.", self.what, k, hint, known.join(", ")));
            }
        }
        Ok(())
    }
}
