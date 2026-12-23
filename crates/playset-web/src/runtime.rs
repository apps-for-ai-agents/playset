use playset_audio::Mixer;
use playset_core::{ops, Core, CoreOptions, Val};
use playset_render::{wgpu, RenderOptions, Renderer};
use playset_scene::{AudioCmd, Input};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = __playsetPanic)]
    fn report_panic(msg: &str);
}

#[wasm_bindgen]
pub struct Runtime {
    core: Core,
    renderer: Renderer,
    mixer: Option<Mixer>,
    held_audio: Vec<AudioCmd>,
    input: Input,
    backend: &'static str,
    info: String,
    hud_bottom: f32,
}

fn new_core(seed: u64) -> Core {
    Core::with_options(&CoreOptions { seed, skip_title: true, ..CoreOptions::default() })
}

fn js_err(msg: &str) -> JsValue {
    js_sys::Error::new(msg).into()
}

#[wasm_bindgen]
impl Runtime {
    pub async fn create(canvas: web_sys::HtmlCanvasElement, prefer: String, seed: f64) -> Result<Runtime, JsValue> {
        std::panic::set_hook(Box::new(|info| {
            let msg = info
                .payload()
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| info.payload().downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "unknown panic".to_string());
            let at = info
                .location()
                .map(|l| {
                    let file = l.file();
                    let short = file.rsplit_once("/src/").map(|(head, tail)| {
                        let krate = head.rsplit('/').next().unwrap_or(head);
                        format!("{krate}/src/{tail}")
                    });
                    format!("{}:{}", short.unwrap_or_else(|| file.to_string()), l.line())
                })
                .unwrap_or_default();
            report_panic(&format!("{msg}\n{at}"));
        }));
        let mut opts = RenderOptions::default();
        opts.backends = Some(match prefer.as_str() {
            "webgl2" => wgpu::Backends::GL,
            "webgpu" => wgpu::Backends::BROWSER_WEBGPU,
            _ => wgpu::Backends::BROWSER_WEBGPU | wgpu::Backends::GL,
        });
        let (w, h) = (canvas.width().max(1), canvas.height().max(1));
        let renderer = Renderer::new_canvas(canvas, opts).await.map_err(|e| js_err(&e))?;
        let info = renderer.backend_name();
        let backend = if info.starts_with("BrowserWebGpu") {
            "webgpu"
        } else if info.starts_with("Gl") {
            "webgl2"
        } else {
            "other"
        };
        let mut core = new_core(seed as u64);
        core.viewport = [w as f32, h as f32];
        Ok(Runtime { core, renderer, mixer: None, held_audio: Vec::new(), input: Input::default(), backend, info, hud_bottom: 0.0 })
    }

    pub fn prelude() -> String {
        crate::PRELUDE.to_string()
    }

    pub fn version() -> String {
        crate::version().to_string()
    }

    pub fn backend(&self) -> String {
        self.backend.to_string()
    }

    pub fn adapter(&self) -> String {
        self.info.clone()
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        self.renderer.resize(w, h);
        self.core.viewport = [w.max(1) as f32, h.max(1) as f32];
    }

    pub fn reset(&mut self, seed: f64) {
        let viewport = self.core.viewport;
        let old = std::mem::replace(&mut self.core, new_core(seed as u64));
        self.core.meshes = old.meshes;
        self.core.viewport = viewport;
        self.input = Input::default();
        if let Some(m) = self.mixer.as_mut() {
            m.handle(&AudioCmd::StopMusic);
        }
    }

    pub fn set_input(&mut self, axes: &[f32], keys: &str) {
        crate::input::decode(axes, keys, &mut self.input);
        self.core.set_input(&self.input);
    }

    pub fn finish_load(&mut self) {
        self.core.finish_load();
    }

    pub fn step_without_script(&mut self) {
        self.core.begin_step();
        self.core.end_step();
    }

    pub fn drain_audio(&mut self) {
        for cmd in self.core.take_audio() {
            match self.mixer.as_mut() {
                Some(m) => m.handle(&cmd),
                None if !matches!(cmd, AudioCmd::Sfx { .. }) => self.held_audio.push(cmd),
                None => {}
            }
        }
    }

    pub fn render(&mut self) {
        for (id, mesh) in self.core.take_new_meshes() {
            self.renderer.upload_mesh(id, &mesh);
        }
        let frame = self.core.frame();
        self.hud_bottom = playset_render::bottom_band(&frame.hud, self.renderer.width as f32, self.renderer.height as f32);
        self.renderer.render(&frame);
    }

    pub fn start_audio(&mut self, sample_rate: f32) {
        if self.mixer.is_none() {
            let mut m = Mixer::new(sample_rate as u32);
            for cmd in self.held_audio.drain(..) {
                m.handle(&cmd);
            }
            self.mixer = Some(m);
        }
    }

    pub fn audio(&mut self, frames: usize) -> Vec<f32> {
        let mut out = vec![0.0f32; frames * 2];
        if let Some(m) = self.mixer.as_mut() {
            m.render(&mut out);
        }
        out
    }

    pub fn op_names() -> String {
        serde_json::to_string(&ops::op_names()).unwrap_or_default()
    }

    pub fn op(&mut self, id: u32, args: &str) -> Result<String, JsValue> {
        let args: Vec<Val> = match serde_json::from_str::<serde_json::Value>(args) {
            Ok(serde_json::Value::Array(a)) => a.iter().map(Val::from_json).collect(),
            Ok(v) => vec![Val::from_json(&v)],
            Err(e) => return Err(js_err(&e.to_string())),
        };
        match ops::call(&mut self.core, id, &args) {
            Ok(Val::Nil) => Ok(String::new()),
            Ok(v) => Ok(v.to_json().to_string()),
            Err(e) => Err(js_err(&e)),
        }
    }

    pub fn take_logs(&mut self) -> String {
        if self.core.logs.is_empty() {
            return String::new();
        }
        std::mem::take(&mut self.core.logs).join("\n")
    }

    pub fn title(&self) -> String {
        self.core.title.clone()
    }

    pub fn state(&self) -> String {
        self.core.state.name().to_string()
    }

    pub fn restart_requested(&self) -> bool {
        self.core.restart_requested()
    }

    pub fn controls(&self) -> String {
        let (ctrl, hints) = self.core.player_controls();
        let pairs = playset_core::hud::control_labels(ctrl, &hints);
        if pairs.is_empty() && self.core.custom_controls.is_none() {
            return String::new();
        }
        let mut m: serde_json::Map<String, serde_json::Value> = pairs.into_iter().map(|(k, v)| (k.to_string(), serde_json::Value::from(v))).collect();
        if let Some(c) = &self.core.custom_controls {
            let parts: Vec<serde_json::Value> = playset_core::hud::custom_control_parts(c).into_iter().map(|(k, l)| serde_json::json!([k, l])).collect();
            m.insert("custom".into(), serde_json::Value::from(parts));
            m.entry("kind").or_insert_with(|| serde_json::Value::from("custom"));
        }
        serde_json::Value::Object(m).to_string()
    }

    pub fn hud_bottom(&self) -> f32 {
        self.hud_bottom
    }

    pub fn status(&self) -> String {
        serde_json::to_string(&self.core.status).unwrap_or_default()
    }
}
