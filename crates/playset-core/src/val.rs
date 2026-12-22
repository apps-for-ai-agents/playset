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
            Val::Str(s) if TOY_PALETTE.iter().any(|(n, _)| n.eq_ignore_ascii_case(s)) => TOY_PALETTE.iter().find(|(n, _)| n.eq_ignore_ascii_case(s)).and_then(|(_, h)| parse_color(h)),
            Val::Str(s) => parse_color(s).or_else(|| {
                let k: String = s.chars().filter(|c| !c.is_whitespace() && *c != '_' && *c != '-').collect::<String>().to_ascii_lowercase();
                CSS_COLORS.iter().find(|(n, _)| *n == k).and_then(|(_, h)| parse_color(&format!("#{h:06x}")))
            }),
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
                let hint = v.str().map(|s| did_you_mean(s, playset_scene::presets::NAMED_COLORS.iter().map(|(n, _)| *n).chain(CSS_COLORS.iter().map(|(n, _)| *n)))).unwrap_or_default();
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

pub const TOY_PALETTE: &[(&str, &str)] = &[("stone", "#cdbfa6"), ("slate", "#9aa6b2"), ("grass", "#72a047"), ("rock", "#b3a794"), ("dirt", "#b08a5e")];

pub const CSS_COLORS: &[(&str, u32)] = &[
    ("aliceblue", 0xf0f8ff), ("antiquewhite", 0xfaebd7), ("aqua", 0x00ffff), ("aquamarine", 0x7fffd4), ("azure", 0xf0ffff), ("beige", 0xf5f5dc),
    ("bisque", 0xffe4c4), ("black", 0x000000), ("blanchedalmond", 0xffebcd), ("blue", 0x0000ff), ("blueviolet", 0x8a2be2), ("brown", 0xa52a2a),
    ("burlywood", 0xdeb887), ("cadetblue", 0x5f9ea0), ("chartreuse", 0x7fff00), ("chocolate", 0xd2691e), ("coral", 0xff7f50),
    ("cornflowerblue", 0x6495ed), ("cornsilk", 0xfff8dc), ("crimson", 0xdc143c), ("cyan", 0x00ffff), ("darkblue", 0x00008b), ("darkcyan", 0x008b8b),
    ("darkgoldenrod", 0xb8860b), ("darkgray", 0xa9a9a9), ("darkgreen", 0x006400), ("darkgrey", 0xa9a9a9), ("darkkhaki", 0xbdb76b),
    ("darkmagenta", 0x8b008b), ("darkolivegreen", 0x556b2f), ("darkorange", 0xff8c00), ("darkorchid", 0x9932cc), ("darkred", 0x8b0000),
    ("darksalmon", 0xe9967a), ("darkseagreen", 0x8fbc8f), ("darkslateblue", 0x483d8b), ("darkslategray", 0x2f4f4f), ("darkslategrey", 0x2f4f4f),
    ("darkturquoise", 0x00ced1), ("darkviolet", 0x9400d3), ("deeppink", 0xff1493), ("deepskyblue", 0x00bfff), ("dimgray", 0x696969),
    ("dimgrey", 0x696969), ("dodgerblue", 0x1e90ff), ("firebrick", 0xb22222), ("floralwhite", 0xfffaf0), ("forestgreen", 0x228b22),
    ("fuchsia", 0xff00ff), ("gainsboro", 0xdcdcdc), ("ghostwhite", 0xf8f8ff), ("gold", 0xffd700), ("goldenrod", 0xdaa520), ("gray", 0x808080),
    ("green", 0x008000), ("greenyellow", 0xadff2f), ("grey", 0x808080), ("honeydew", 0xf0fff0), ("hotpink", 0xff69b4), ("indianred", 0xcd5c5c),
    ("indigo", 0x4b0082), ("ivory", 0xfffff0), ("khaki", 0xf0e68c), ("lavender", 0xe6e6fa), ("lavenderblush", 0xfff0f5), ("lawngreen", 0x7cfc00),
    ("lemonchiffon", 0xfffacd), ("lightblue", 0xadd8e6), ("lightcoral", 0xf08080), ("lightcyan", 0xe0ffff), ("lightgoldenrodyellow", 0xfafad2),
    ("lightgray", 0xd3d3d3), ("lightgreen", 0x90ee90), ("lightgrey", 0xd3d3d3), ("lightpink", 0xffb6c1), ("lightsalmon", 0xffa07a),
    ("lightseagreen", 0x20b2aa), ("lightskyblue", 0x87cefa), ("lightslategray", 0x778899), ("lightslategrey", 0x778899), ("lightsteelblue", 0xb0c4de),
    ("lightyellow", 0xffffe0), ("lime", 0x00ff00), ("limegreen", 0x32cd32), ("linen", 0xfaf0e6), ("magenta", 0xff00ff), ("maroon", 0x800000),
    ("mediumaquamarine", 0x66cdaa), ("mediumblue", 0x0000cd), ("mediumorchid", 0xba55d3), ("mediumpurple", 0x9370db), ("mediumseagreen", 0x3cb371),
    ("mediumslateblue", 0x7b68ee), ("mediumspringgreen", 0x00fa9a), ("mediumturquoise", 0x48d1cc), ("mediumvioletred", 0xc71585),
    ("midnightblue", 0x191970), ("mintcream", 0xf5fffa), ("mistyrose", 0xffe4e1), ("moccasin", 0xffe4b5), ("navajowhite", 0xffdead),
    ("navy", 0x000080), ("oldlace", 0xfdf5e6), ("olive", 0x808000), ("olivedrab", 0x6b8e23), ("orange", 0xffa500), ("orangered", 0xff4500),
    ("orchid", 0xda70d6), ("palegoldenrod", 0xeee8aa), ("palegreen", 0x98fb98), ("paleturquoise", 0xafeeee), ("palevioletred", 0xdb7093),
    ("papayawhip", 0xffefd5), ("peachpuff", 0xffdab9), ("peru", 0xcd853f), ("pink", 0xffc0cb), ("plum", 0xdda0dd), ("powderblue", 0xb0e0e6),
    ("purple", 0x800080), ("rebeccapurple", 0x663399), ("red", 0xff0000), ("rosybrown", 0xbc8f8f), ("royalblue", 0x4169e1), ("saddlebrown", 0x8b4513),
    ("salmon", 0xfa8072), ("sandybrown", 0xf4a460), ("seagreen", 0x2e8b57), ("seashell", 0xfff5ee), ("sienna", 0xa0522d), ("silver", 0xc0c0c0),
    ("skyblue", 0x87ceeb), ("slateblue", 0x6a5acd), ("slategray", 0x708090), ("slategrey", 0x708090), ("snow", 0xfffafa), ("springgreen", 0x00ff7f),
    ("steelblue", 0x4682b4), ("tan", 0xd2b48c), ("teal", 0x008080), ("thistle", 0xd8bfd8), ("tomato", 0xff6347), ("turquoise", 0x40e0d0),
    ("violet", 0xee82ee), ("wheat", 0xf5deb3), ("white", 0xffffff), ("whitesmoke", 0xf5f5f5), ("yellow", 0xffff00), ("yellowgreen", 0x9acd32),
];
