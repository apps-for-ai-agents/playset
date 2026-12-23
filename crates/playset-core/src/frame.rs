use glam::{Mat4, Vec3};
use std::rc::Rc;

use playset_mesh::AnimState;
use playset_scene::{flags, Frame, Instance, PointLight};

use crate::world::{Entity, EntityId, Skel};
use crate::Core;

pub const FADE_HIDE_NEAR_M: f32 = 1.5;
pub const FADE_HIDE_SPAN: f32 = 1.25;

pub fn fills_view(eye: Vec3, center: Vec3, half: Vec3) -> bool {
    ((eye - center).abs() - half).max_element() < FADE_HIDE_NEAR_M || eye.distance(center) < half.length() * FADE_HIDE_SPAN
}

impl Core {
    pub fn local_matrix(&self, e: &Entity) -> Mat4 {
        let (pos, rot) = e.animated_pose(self.time);
        let s = e.squash;
        let sq = Vec3::new(1.0 + s * 0.5, 1.0 - s, 1.0 + s * 0.5);
        Mat4::from_scale_rotation_translation(e.scale * sq, rot, pos)
    }

    pub fn world_matrix(&self, id: EntityId) -> Mat4 {
        let mut m = Mat4::IDENTITY;
        let mut cur = Some(id);
        let mut depth = 0;
        while let Some(c) = cur {
            let Some(e) = self.store.get(c) else { break };
            m = self.local_matrix(e) * m;
            cur = e.parent;
            depth += 1;
            if depth > 16 {
                break;
            }
        }
        m
    }

    pub fn world_pos(&self, id: EntityId) -> Vec3 {
        match self.store.get(id) {
            Some(e) if e.parent.is_some() => self.world_matrix(id).transform_point3(Vec3::ZERO),
            Some(e) => e.pos,
            None => Vec3::ZERO,
        }
    }

    pub fn build_frame(&self, camera: playset_scene::Camera) -> Frame {
        let eye = Vec3::from(camera.eye);
        let mut f = Frame { camera, env: self.env.clone(), time: self.real_time, ..Frame::default() };
        f.instances.reserve(self.store.count * 2);
        for e in self.store.iter() {
            if !e.visible {
                continue;
            }
            if e.cam_fade > 0.5 && e.parent.is_none() && fills_view(eye, e.world_center(), e.world_half()) {
                continue;
            }
            if e.invuln > 0.0 && ((e.invuln * 14.0) as i32) % 2 == 1 {
                continue;
            }
            let world = self.world_matrix(e.id);
            let flash = (e.flash / 0.18).clamp(0.0, 1.0);
            let mut tint = e.tint;
            if flash > 0.0 {
                for i in 0..3 {
                    tint[i] += (e.flash_color[i] * 2.5 - tint[i]) * flash;
                }
            }
            let emissive = e.emissive + flash * 1.5;
            let anim = AnimState {
                time: self.time + e.bob_phase,
                speed: if e.ctrl.is_some() { e.ctrl_state.speed } else { Vec3::new(e.vel.x, 0.0, e.vel.z).length() },
                vertical_speed: e.vel.y,
                grounded: e.ctrl_state.grounded || e.ctrl.is_none(),
                turn: e.turn,
                action: e.action,
                distance: e.anim_dist,
            };
            let mut posed: Vec<(*const Skel, Vec<Mat4>)> = Vec::new();
            let decor_fades = e.cam_fade > 0.0 && e.visual.iter().any(crate::camera::is_decor);
            for p in &e.visual {
                let pm = match &p.skel {
                    None => Mat4::IDENTITY,
                    Some(s) if !s.animated => s.rest.get(p.idx).copied().unwrap_or(Mat4::IDENTITY),
                    Some(s) => {
                        let ptr = Rc::as_ptr(s);
                        match posed.iter().find(|(q, _)| *q == ptr) {
                            Some((_, v)) => v.get(p.idx).copied().unwrap_or(Mat4::IDENTITY),
                            None => {
                                let v = s.prefab.pose(&anim);
                                let m = v.get(p.idx).copied().unwrap_or(Mat4::IDENTITY);
                                posed.push((ptr, v));
                                m
                            }
                        }
                    }
                };
                let m = world * p.local * pm;
                let mut t = [tint[0] * p.tint[0], tint[1] * p.tint[1], tint[2] * p.tint[2], tint[3] * p.tint[3]];
                let mut fl = e.flags | p.flags;
                if e.cam_fade > 0.0 && (!decor_fades || crate::camera::is_decor(p)) {
                    t[3] *= 1.0 - 0.75 * e.cam_fade;
                    fl |= flags::FADE;
                }
                f.instances.push(Instance { mesh: p.mesh, model: m.to_cols_array_2d(), tint: t, emissive, flags: fl });
            }
            if let Some((c, i, r)) = e.light {
                let p = world.transform_point3(e.light_off);
                f.lights.push(PointLight { pos: p.into(), color: c, intensity: i, range: r });
            }
        }
        self.fx.particles(&mut f.particles);
        f.fade = [self.juice.flash[0], self.juice.flash[1], self.juice.flash[2], self.juice.flash_a];
        if self.fade_a > 0.0 {
            f.fade = [0.02, 0.02, 0.05, self.fade_a.max(f.fade[3])];
        }
        self.build_hud(&mut f.hud, 0.0);
        const K: f32 = 1.5;
        for h in f.hud.iter_mut() {
            match h {
                playset_scene::HudItem::Text { offset, size, .. } => {
                    *offset = [offset[0] * K, offset[1] * K];
                    *size *= K;
                }
                playset_scene::HudItem::Rect { offset, size, radius, .. } | playset_scene::HudItem::Bar { offset, size, radius, .. } => {
                    *offset = [offset[0] * K, offset[1] * K];
                    *size = [size[0] * K, size[1] * K];
                    *radius *= K;
                }
                playset_scene::HudItem::WorldText { size, .. } => *size *= K,
                playset_scene::HudItem::WorldBar { .. } => {}
            }
        }
        f
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_faded_banner_over_the_camera_is_hidden_but_a_far_tree_still_dithers() {
        let banner_half = Vec3::new(6.0, 2.0, 0.2);
        assert!(fills_view(Vec3::new(0.0, 5.0, -1.0), Vec3::new(0.0, 5.0, 0.0), banner_half));
        assert!(fills_view(Vec3::new(1.0, 4.0, -4.0), Vec3::new(0.0, 5.0, 0.0), banner_half));
        let tree_half = Vec3::new(1.5, 3.0, 1.5);
        assert!(!fills_view(Vec3::new(0.0, 3.0, -9.0), Vec3::new(0.0, 3.0, 0.0), tree_half));
    }
}
