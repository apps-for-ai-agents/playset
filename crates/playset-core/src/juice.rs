use glam::Vec3;
use playset_scene::AudioCmd;

use crate::world::EntityId;
use crate::Core;

#[derive(Clone, Debug, Default)]
pub struct Juice {
    pub trauma: f32,
    pub hitstop: f32,
    pub slow_scale: f32,
    pub slow_left: f32,
    pub flash: [f32; 3],
    pub flash_a: f32,
    pub flash_peak: f32,
    pub flash_dur: f32,
    pub shake_t: f32,
    pub phase: [f32; 6],
}

fn noise(t: f32, p: f32) -> f32 {
    (t * 13.1 + p).sin() * 0.55 + (t * 23.7 + p * 1.7).sin() * 0.3 + (t * 41.3 + p * 2.3).sin() * 0.15
}

impl Core {
    pub fn shake(&mut self, amount: f32) {
        self.juice.trauma = (self.juice.trauma + amount.max(0.0)).min(1.0);
    }

    pub fn hitstop(&mut self, secs: f32) {
        self.juice.hitstop = self.juice.hitstop.max(secs.clamp(0.0, 0.5));
    }

    pub fn slowmo(&mut self, scale: f32, secs: f32) {
        self.juice.slow_scale = scale.clamp(0.02, 1.0);
        self.juice.slow_left = secs.max(0.0);
    }

    pub fn flash_screen(&mut self, color: [f32; 3], alpha: f32, secs: f32) {
        self.juice.flash = color;
        self.juice.flash_peak = alpha.clamp(0.0, 1.0);
        self.juice.flash_a = self.juice.flash_peak;
        self.juice.flash_dur = secs.max(0.01);
    }

    pub fn squash(&mut self, id: EntityId, amount: f32) {
        if let Some(e) = self.store.get_mut(id) {
            e.squash_v += amount * 14.0;
        }
    }

    pub fn time_scale(&self) -> f32 {
        if self.juice.slow_left > 0.0 {
            let k = (self.juice.slow_left / 0.25).min(1.0);
            1.0 + (self.juice.slow_scale - 1.0) * k
        } else {
            1.0
        }
    }

    pub fn step_juice(&mut self, real_dt: f32) {
        let j = &mut self.juice;
        j.trauma = (j.trauma - real_dt * 1.4).max(0.0);
        j.shake_t += real_dt;
        if j.slow_left > 0.0 {
            j.slow_left -= real_dt;
        }
        if j.flash_a > 0.0 {
            j.flash_a = (j.flash_a - j.flash_peak * real_dt / j.flash_dur).max(0.0);
        }
    }

    pub fn shake_offset(&self) -> (Vec3, f32) {
        let s = self.juice.trauma * self.juice.trauma * self.shake_scale;
        if s <= 0.0 {
            return (Vec3::ZERO, 0.0);
        }
        let t = self.juice.shake_t;
        let p = &self.juice.phase;
        (Vec3::new(noise(t, p[0]), noise(t, p[1]) * 0.7, noise(t, p[2])) * 0.55 * s, noise(t, p[3]) * 0.06 * s)
    }

    pub fn step_squash(&mut self, dt: f32) {
        for e in self.store.iter_mut() {
            if e.squash != 0.0 || e.squash_v != 0.0 {
                let k = 260.0;
                let c = 14.0;
                let a = -k * e.squash - c * e.squash_v;
                e.squash_v += a * dt;
                e.squash += e.squash_v * dt;
                e.squash = e.squash.clamp(-0.6, 0.6);
                if e.squash.abs() < 1e-4 && e.squash_v.abs() < 1e-3 {
                    e.squash = 0.0;
                    e.squash_v = 0.0;
                }
            }
        }
    }

    pub fn sfx(&mut self, name: &str, volume: f32, pitch: f32, pan: f32) {
        if self.muted_sfx {
            return;
        }
        self.audio.push(AudioCmd::Sfx { name: name.to_string(), volume, pitch, pan });
    }

    pub fn fx_at(&mut self, preset: &str, pos: Vec3, color: Option<[f32; 3]>, scale: f32) -> bool {
        let opts = playset_fx::EmitOpts { color, scale, count: None, dir: None };
        self.fx.emit(preset, pos, &opts)
    }

    pub fn pop_text(&mut self, pos: Vec3, text: &str) {
        self.popups.push(crate::hud::Popup { pos, text: text.to_string(), age: 0.0, life: 0.9, color: [1.0, 0.92, 0.45, 1.0] });
    }

    pub fn banner(&mut self, text: &str, secs: f32) {
        self.banner_text = Some((text.to_string(), 0.0, secs.max(0.3)));
    }
}
