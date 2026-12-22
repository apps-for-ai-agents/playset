use crate::gfx::{Gfx, Look};
use crate::ops::{self, Stub};
use playset_audio::Mixer;
use playset_core::Core;
use playset_scene::{AudioCmd, Input};
use serde_json::Value;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = __playsetPanic)]
    fn report_panic(msg: &str);
}

#[wasm_bindgen]
pub struct Runtime {
    core: Core,
    gfx: Gfx,
    mixer: Option<Mixer>,
    held_audio: Vec<AudioCmd>,
    input: Input,
    stub: Stub,
    offset: [f32; 2],
    time: f32,
}

fn keep_before_audio(cmd: &AudioCmd) -> bool {
    !matches!(cmd, AudioCmd::Sfx { .. })
}

#[wasm_bindgen]
impl Runtime {
    pub async fn create(canvas: web_sys::HtmlCanvasElement, backend: String, seed: f64) -> Result<Runtime, JsValue> {
        std::panic::set_hook(Box::new(|info| report_panic(&info.to_string())));
        let gfx = Gfx::new(canvas, &backend).await.map_err(|e| JsValue::from_str(&e))?;
        Ok(Runtime {
            core: Core::new(seed as u64),
            gfx,
            mixer: None,
            held_audio: Vec::new(),
            input: Input::default(),
            stub: Stub::default(),
            offset: [0.0; 2],
            time: 0.0,
        })
    }

    pub fn prelude() -> String {
        crate::PRELUDE.to_string()
    }

    pub fn version() -> String {
        crate::version().to_string()
    }

    pub fn backend(&self) -> String {
        self.gfx.backend.to_string()
    }

    pub fn adapter(&self) -> String {
        self.gfx.info.clone()
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        self.gfx.resize(w, h);
    }

    pub fn set_input(&mut self, axes: &[f32], keys: &str) {
        crate::input::decode(axes, keys, &mut self.input);
    }

    pub fn step(&mut self, dt: f32) {
        self.core.set_input(&self.input);
        self.core.step(dt);
        self.time += dt;
        self.offset[0] = (self.offset[0] + self.input.move_dir[0] * dt * 0.8).clamp(-0.8, 0.8);
        self.offset[1] = (self.offset[1] + self.input.move_dir[1] * dt * 0.8).clamp(-0.8, 0.8);
        for cmd in self.core.take_audio() {
            match self.mixer.as_mut() {
                Some(m) => m.handle(&cmd),
                None if keep_before_audio(&cmd) => self.held_audio.push(cmd),
                None => {}
            }
        }
        for (_id, _mesh) in self.core.take_new_meshes() {}
    }

    pub fn render(&mut self) {
        let _frame = self.core.frame();
        let jump = if self.input.jump { 3.0 } else { 1.0 };
        let look = Look { time: self.time, offset: self.offset, color: self.stub.color, spin: self.stub.spin * jump };
        self.gfx.render(&look);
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
        serde_json::to_string(ops::NAMES).unwrap_or_default()
    }

    pub fn op(&mut self, id: u32, args: &str) -> Result<String, JsValue> {
        let args: Vec<Value> = serde_json::from_str(args).map_err(|e| JsValue::from_str(&e.to_string()))?;
        let st = &self.core.status;
        let r = ops::call(&mut self.stub, st.time, st.frame, id, &args).map_err(|e| JsValue::from_str(&e))?;
        Ok(if r.is_null() { String::new() } else { r.to_string() })
    }

    pub fn title(&self) -> String {
        self.stub.title.clone()
    }

    pub fn controls(&self) -> String {
        if self.stub.controls.is_null() {
            String::new()
        } else {
            self.stub.controls.to_string()
        }
    }

    pub fn status(&self) -> String {
        serde_json::to_string(&self.core.status).unwrap_or_default()
    }
}
