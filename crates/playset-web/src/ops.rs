use serde_json::{json, Value};

pub struct Stub {
    pub title: String,
    pub color: [f32; 3],
    pub spin: f32,
    pub controls: Value,
}

impl Default for Stub {
    fn default() -> Self {
        Stub { title: String::new(), color: [0.95, 0.75, 0.25], spin: 0.8, controls: Value::Null }
    }
}

pub const NAMES: &[&str] = &["title", "color", "spin", "controls", "time", "frame"];

pub fn call(stub: &mut Stub, time: f32, frame: u64, id: u32, args: &[Value]) -> Result<Value, String> {
    let a0 = args.first().cloned().unwrap_or(Value::Null);
    match NAMES.get(id as usize).copied() {
        Some("title") => {
            stub.title = a0.as_str().unwrap_or_default().to_string();
            Ok(Value::Null)
        }
        Some("color") => {
            let s = a0.as_str().unwrap_or_default();
            stub.color = playset_scene::parse_color(s).ok_or_else(|| format!("unknown colour \"{s}\""))?;
            Ok(Value::Null)
        }
        Some("spin") => {
            stub.spin = a0.as_f64().unwrap_or(0.0) as f32;
            Ok(Value::Null)
        }
        Some("controls") => {
            stub.controls = a0;
            Ok(Value::Null)
        }
        Some("time") => Ok(json!(time)),
        Some("frame") => Ok(json!(frame)),
        _ => Err(format!("unknown op {id}")),
    }
}
