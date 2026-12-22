use playset_scene::Input;

pub const MOVE_X: usize = 0;
pub const MOVE_Y: usize = 1;
pub const AIM_X: usize = 2;
pub const AIM_Y: usize = 3;
pub const AIM_ACTIVE: usize = 4;
pub const JUMP: usize = 5;
pub const FIRE: usize = 6;
pub const ACTION: usize = 7;
pub const ALT: usize = 8;
pub const PAUSE: usize = 9;
pub const POINTER_VALID: usize = 10;
pub const POINTER_X: usize = 11;
pub const POINTER_Y: usize = 12;
pub const POINTER_DOWN: usize = 13;
pub const LEN: usize = 14;

fn at(a: &[f32], i: usize) -> f32 {
    a.get(i).copied().filter(|v| v.is_finite()).unwrap_or(0.0)
}

fn on(a: &[f32], i: usize) -> bool {
    at(a, i) > 0.5
}

pub fn decode(a: &[f32], keys: &str, out: &mut Input) {
    let mut mx = at(a, MOVE_X).clamp(-1.0, 1.0);
    let mut my = at(a, MOVE_Y).clamp(-1.0, 1.0);
    let len = (mx * mx + my * my).sqrt();
    if len > 1.0 {
        mx /= len;
        my /= len;
    }
    out.move_dir = [mx, my];
    out.aim = [at(a, AIM_X), at(a, AIM_Y)];
    out.aim_active = on(a, AIM_ACTIVE);
    out.jump = on(a, JUMP);
    out.fire = on(a, FIRE);
    out.action = on(a, ACTION);
    out.alt = on(a, ALT);
    out.pause = on(a, PAUSE);
    out.pointer = if on(a, POINTER_VALID) { Some([at(a, POINTER_X), at(a, POINTER_Y)]) } else { None };
    out.pointer_down = on(a, POINTER_DOWN);
    out.keys.clear();
    out.keys.extend(keys.split_whitespace().map(str::to_string));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagonal_is_normalised_and_keys_split() {
        let mut a = [0.0f32; LEN];
        a[MOVE_X] = 1.0;
        a[MOVE_Y] = 1.0;
        a[JUMP] = 1.0;
        a[POINTER_VALID] = 1.0;
        a[POINTER_X] = 0.25;
        a[POINTER_Y] = -0.5;
        let mut i = Input::default();
        decode(&a, "KeyW Space", &mut i);
        assert!((i.move_dir[0] - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
        assert!(i.jump && !i.fire);
        assert_eq!(i.pointer, Some([0.25, -0.5]));
        assert_eq!(i.keys, vec!["KeyW".to_string(), "Space".to_string()]);
    }

    #[test]
    fn short_or_bad_arrays_are_safe() {
        let mut i = Input::default();
        decode(&[f32::NAN], "", &mut i);
        assert_eq!(i.move_dir, [0.0, 0.0]);
        assert_eq!(i.pointer, None);
    }
}
