use crate::dsp::semis;
use crate::rng::Rng;
use crate::synth::{Layer, Patch, Wave};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cat {
    Impact,
    Ui,
    Signal,
    Foley,
    Move,
    Pickup,
    Reward,
    Combat,
    Big,
    World,
    Stinger,
}

impl Cat {
    pub fn target_lufs(self) -> f32 {
        match self {
            Cat::Impact => -21.0,
            Cat::Ui => -25.0,
            Cat::Signal => -20.0,
            Cat::Foley => -26.0,
            Cat::Move => -22.0,
            Cat::Pickup => -19.0,
            Cat::Reward => -17.0,
            Cat::Combat => -18.0,
            Cat::Big => -14.0,
            Cat::World => -21.0,
            Cat::Stinger => -16.0,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Cat::Impact => "impact",
            Cat::Ui => "ui",
            Cat::Signal => "signal",
            Cat::Foley => "foley",
            Cat::Move => "move",
            Cat::Pickup => "pickup",
            Cat::Reward => "reward",
            Cat::Combat => "combat",
            Cat::Big => "big",
            Cat::World => "world",
            Cat::Stinger => "stinger",
        }
    }
}

pub struct SfxDef {
    pub name: &'static str,
    pub cat: Cat,
    pub build: fn(&mut Rng) -> Patch,
    pub max: u8,
    pub duck: f32,
    pub prio: u8,
}

const fn d(name: &'static str, cat: Cat, build: fn(&mut Rng) -> Patch, max: u8, duck: f32, prio: u8) -> SfxDef {
    SfxDef { name, cat, build, max, duck, prio }
}

pub static SFX: &[SfxDef] = &[
    d("jump", Cat::Move, jump, 3, 0.0, 2),
    d("double_jump", Cat::Move, double_jump, 3, 0.0, 2),
    d("land", Cat::Move, land, 3, 0.0, 1),
    d("step", Cat::Foley, step, 4, 0.0, 0),
    d("coin", Cat::Pickup, coin, 5, 0.0, 2),
    d("gem", Cat::Pickup, gem, 4, 0.0, 2),
    d("pickup", Cat::Pickup, pickup, 4, 0.0, 2),
    d("powerup", Cat::Reward, powerup, 2, 3.0, 3),
    d("heal", Cat::Pickup, heal, 2, 0.0, 2),
    d("hit", Cat::Impact, hit, 4, 2.0, 2),
    d("hurt", Cat::Combat, hurt, 2, 3.0, 3),
    d("death", Cat::Reward, death, 1, 5.0, 4),
    d("explosion", Cat::Big, explosion, 3, 6.0, 4),
    d("small_explosion", Cat::Combat, small_explosion, 4, 3.0, 3),
    d("laser", Cat::Combat, laser, 5, 0.0, 1),
    d("shoot", Cat::Impact, shoot, 5, 0.0, 1),
    d("shotgun", Cat::Combat, shotgun, 2, 4.0, 3),
    d("click", Cat::Ui, click, 3, 0.0, 1),
    d("select", Cat::Ui, select, 2, 0.0, 2),
    d("back", Cat::Ui, back, 2, 0.0, 2),
    d("win", Cat::Stinger, win, 1, 9.0, 5),
    d("lose", Cat::Stinger, lose, 1, 9.0, 5),
    d("whoosh", Cat::Move, whoosh, 3, 0.0, 1),
    d("dash", Cat::Move, dash, 2, 0.0, 2),
    d("splash", Cat::World, splash, 3, 0.0, 2),
    d("bounce", Cat::Move, bounce, 4, 0.0, 1),
    d("boing", Cat::Move, boing, 2, 0.0, 2),
    d("boost", Cat::World, boost, 2, 2.0, 3),
    d("countdown", Cat::Signal, countdown, 2, 3.0, 4),
    d("go", Cat::Signal, go, 1, 4.0, 4),
    d("alarm", Cat::Signal, alarm, 1, 3.0, 3),
    d("magic", Cat::Pickup, magic, 3, 0.0, 2),
    d("door", Cat::World, door, 2, 0.0, 2),
    d("chest", Cat::Reward, chest, 1, 3.0, 3),
    d("build", Cat::World, build, 3, 0.0, 2),
    d("place", Cat::Impact, place, 4, 0.0, 1),
    d("harvest", Cat::World, harvest, 3, 0.0, 1),
    d("water_pour", Cat::World, water_pour, 1, 0.0, 1),
    d("plant", Cat::Foley, plant, 3, 0.0, 1),
    d("swing", Cat::Move, swing, 3, 0.0, 1),
    d("bow", Cat::Impact, bow, 3, 0.0, 2),
    d("cannon", Cat::Big, cannon, 2, 5.0, 4),
    d("enemy_die", Cat::Combat, enemy_die, 4, 0.0, 2),
    d("level_up", Cat::Reward, level_up, 1, 5.0, 4),
    d("ui_hover", Cat::Ui, ui_hover, 2, 0.0, 0),
    d("error", Cat::Ui, error, 2, 0.0, 2),
    d("pop", Cat::Pickup, pop, 4, 0.0, 1),
    d("punch", Cat::Impact, punch, 4, 2.0, 2),
    d("throw", Cat::Move, throw, 3, 0.0, 1),
    d("unlock", Cat::Reward, unlock, 1, 3.0, 3),
    d("checkpoint", Cat::Reward, checkpoint, 1, 3.0, 3),
    d("tick", Cat::Ui, tick, 3, 0.0, 1),
];

pub static ALIASES: &[(&str, &str)] = &[
    ("double-jump", "double_jump"),
    ("doublejump", "double_jump"),
    ("smallexplosion", "small_explosion"),
    ("small-explosion", "small_explosion"),
    ("explode", "explosion"),
    ("boom", "explosion"),
    ("pickup_coin", "coin"),
    ("collect", "pickup"),
    ("item", "pickup"),
    ("power_up", "powerup"),
    ("power-up", "powerup"),
    ("damage", "hurt"),
    ("die", "death"),
    ("gameover", "lose"),
    ("game_over", "lose"),
    ("victory", "win"),
    ("fanfare", "win"),
    ("fire", "shoot"),
    ("blaster", "shoot"),
    ("pew", "laser"),
    ("hover", "ui_hover"),
    ("confirm", "select"),
    ("cancel", "back"),
    ("beep", "countdown"),
    ("start", "go"),
    ("spell", "magic"),
    ("sparkle", "magic"),
    ("treasure", "chest"),
    ("place_block", "place"),
    ("pour", "water_pour"),
    ("water", "splash"),
    ("sword", "swing"),
    ("slash", "swing"),
    ("arrow", "bow"),
    ("kill", "enemy_die"),
    ("levelup", "level_up"),
    ("level-up", "level_up"),
    ("deny", "error"),
    ("denied", "error"),
    ("buzz", "error"),
    ("bubble", "pop"),
    ("dash_whoosh", "dash"),
];

pub fn index(name: &str) -> Option<usize> {
    let n = name.trim();
    if let Some(i) = SFX.iter().position(|d| d.name.eq_ignore_ascii_case(n)) {
        return Some(i);
    }
    let a = ALIASES.iter().find(|(a, _)| a.eq_ignore_ascii_case(n))?;
    SFX.iter().position(|d| d.name == a.1)
}

fn j(r: &mut Rng, st: f32) -> f32 {
    semis(r.range(-st, st))
}

fn jump(r: &mut Rng) -> Patch {
    let k = j(r, 0.6);
    let len = r.vary(0.17, 0.08);
    Patch::new()
        .with(
            Layer::sq(280.0 * k)
                .duty(0.22, 0.45, len)
                .slide(0.0, 12.0, len * 0.75, 1.7)
                .env(0.003, len * 0.7, 0.0, 0.03)
                .hold(len * 0.3)
                .curve(1)
                .lp(6000.0, 3500.0, len, 0.7)
                .amp(0.5),
        )
        .with(Layer::tri(140.0 * k).slide(0.0, 12.0, len * 0.75, 1.7).env(0.003, len * 0.8, 0.0, 0.03).amp(0.7))
        .rev(0.04)
}

fn double_jump(r: &mut Rng) -> Patch {
    let k = j(r, 0.5);
    let len = r.vary(0.2, 0.08);
    Patch::new()
        .with(
            Layer::sq(420.0 * k)
                .duty(0.15, 0.4, len)
                .slide(0.0, 14.0, len * 0.7, 1.6)
                .env(0.002, len * 0.7, 0.0, 0.03)
                .hold(len * 0.25)
                .curve(1)
                .lp(7000.0, 4000.0, len, 0.7)
                .amp(0.4),
        )
        .with(Layer::tri(210.0 * k).slide(0.0, 14.0, len * 0.7, 1.6).env(0.002, len * 0.8, 0.0, 0.03).amp(0.55))
        .with(Layer::sine(1760.0 * k).fm(4.0, 3.0, 0.3, 0.2).at(0.05).perc(0.001, 0.25).amp(0.16).pan(0.3))
        .with(Layer::sine(2637.0 * k).fm(4.0, 2.5, 0.2, 0.2).at(0.09).perc(0.001, 0.22).amp(0.12).pan(-0.3))
        .with(Layer::noise(Wave::Pink).bp(900.0, 4000.0, len, 1.2).env(0.04, len, 0.0, 0.03).amp(0.5))
        .rev(0.1)
}

fn land(r: &mut Rng) -> Patch {
    let k = j(r, 1.0);
    Patch::new()
        .with(Layer::sine(120.0 * k).slide(4.0, -8.0, 0.07, 1.5).perc(0.001, 0.13).amp(1.0))
        .with(Layer::noise(Wave::Brown).lp(r.vary(1400.0, 0.2), 250.0, 0.1, 0.8).perc(0.001, 0.11).curve(3).amp(0.9))
        .with(Layer::noise(Wave::Pink).bp(r.vary(2200.0, 0.2), 900.0, 0.08, 0.8).perc(0.002, 0.07).curve(3).amp(0.25))
}

fn step(r: &mut Rng) -> Patch {
    let k = j(r, 1.5);
    let c = r.vary(1600.0, 0.3);
    let len = r.vary(0.055, 0.25);
    Patch::new()
        .with(Layer::noise(Wave::Pink).bp(c, c * 0.6, len, 1.1).perc(0.002, len).curve(3).amp(1.0))
        .with(Layer::noise(Wave::White).hp(r.vary(3500.0, 0.2), 3000.0, 0.0, 0.7).perc(0.001, len * 0.4).curve(3).amp(0.15).at(r.range(0.0, 0.012)))
        .with(Layer::sine(95.0 * k).slide(3.0, -3.0, 0.03, 1.0).perc(0.001, 0.045).amp(0.55))
}

fn coin(r: &mut Rng) -> Patch {
    let k = j(r, 0.12);
    let f = 987.77 * k;
    let t2 = r.vary(0.072, 0.06);
    let tail = r.vary(0.34, 0.1);
    Patch::new()
        .with(Layer::sq(f).duty(0.5, 0.5, 0.0).step(t2, 5.0).env(0.001, tail, 0.0, 0.02).hold(t2).curve(2).lp(9000.0, 7000.0, tail, 0.7).amp(0.42))
        .with(Layer::sine(f * 2.0).step(t2, 5.0).fm(2.0, 1.2, 0.1, 0.25).env(0.001, tail * 0.8, 0.0, 0.02).hold(t2).amp(0.16))
        .rev(0.1)
}

fn gem(r: &mut Rng) -> Patch {
    let k = j(r, 0.2);
    let base = 1318.5 * k;
    let gap = r.vary(0.045, 0.1);
    let mut p = Patch::new();
    for (i, s) in [0.0f32, 4.0, 7.0, 12.0].iter().enumerate() {
        p = p.with(
            Layer::sine(base * semis(*s))
                .fm(4.0, 3.0, 0.3, 0.25)
                .at(i as f32 * gap)
                .perc(0.001, 0.35 + i as f32 * 0.08)
                .curve(3)
                .amp(0.28)
                .pan(-0.3 + i as f32 * 0.2),
        );
    }
    p.with(Layer::noise(Wave::White).hp(7000.0, 9000.0, 0.3, 0.8).env(0.003, 0.3, 0.0, 0.03).curve(3).amp(0.05)).rev(0.22)
}

fn pickup(r: &mut Rng) -> Patch {
    let k = j(r, 0.4);
    Patch::new()
        .with(Layer::tri(520.0 * k).slide(0.0, 19.0, 0.07, 1.0).env(0.002, 0.1, 0.0, 0.02).hold(0.03).amp(0.6))
        .with(Layer::sq(1568.0 * k).duty(0.25, 0.25, 0.0).at(0.055).perc(0.001, 0.13).lp(6000.0, 4000.0, 0.1, 0.7).amp(0.22))
        .with(Layer::sine(3136.0 * k).at(0.055).perc(0.001, 0.09).amp(0.08))
        .rev(0.08)
}

fn powerup(r: &mut Rng) -> Patch {
    let k = j(r, 0.3);
    let dt = r.vary(0.05, 0.05);
    let mut lead = Layer::sq(523.25 * k).duty(0.5, 0.125, 0.45).env(0.002, 0.3, 0.0, 0.05).hold(dt * 6.0).vib(7.0, 0.25, dt * 6.0).lp(7000.0, 7000.0, 0.0, 0.7).amp(0.38);
    let mut oct = Layer::tri(261.63 * k).env(0.002, 0.3, 0.0, 0.05).hold(dt * 6.0).amp(0.4);
    let iv = [4.0, 3.0, 5.0, 4.0, 3.0, 5.0];
    for (i, s) in iv.iter().enumerate() {
        lead = lead.step(dt * (i + 1) as f32, *s);
        oct = oct.step(dt * (i + 1) as f32, *s);
    }
    Patch::new()
        .with(lead)
        .with(oct)
        .with(Layer::saw(130.8 * k).slide(0.0, 24.0, dt * 6.0, 1.0).lp(500.0, 5000.0, dt * 6.0, 1.2).env(0.01, 0.25, 0.0, 0.05).hold(dt * 5.0).amp(0.2).unison(2, 9.0, 0.8))
        .rev(0.15)
        .dly(0.08)
}

fn heal(r: &mut Rng) -> Patch {
    let k = j(r, 0.2);
    let gap = r.vary(0.075, 0.08);
    let mut p = Patch::new();
    for (i, s) in [0.0f32, 4.0, 7.0, 12.0].iter().enumerate() {
        p = p.with(
            Layer::sine(659.25 * k * semis(*s))
                .fm(1.0, 0.9, 0.1, 0.4)
                .at(i as f32 * gap)
                .env(0.012, 0.55, 0.0, 0.1)
                .curve(2)
                .trem(8.0, 0.25)
                .amp(0.3)
                .pan(-0.25 + i as f32 * 0.17),
        );
    }
    p.with(Layer::noise(Wave::Pink).bp(5000.0, 8000.0, 0.5, 2.0).env(0.15, 0.4, 0.0, 0.1).trem(13.0, 0.6).amp(0.12))
        .with(Layer::sine(329.6 * k).env(0.05, 0.5, 0.0, 0.1).amp(0.18))
        .rev(0.35)
}

fn hit(r: &mut Rng) -> Patch {
    let k = j(r, 1.2);
    Patch::new()
        .with(Layer::noise(Wave::White).bp(r.vary(2600.0, 0.2), 700.0, 0.08, 0.9).perc(0.0005, 0.09).curve(3).drive(0.8).amp(0.9))
        .with(Layer::sq(220.0 * k).duty(0.4, 0.4, 0.0).slide(0.0, -18.0, 0.1, 1.5).perc(0.001, 0.11).lp(3500.0, 900.0, 0.1, 0.8).amp(0.45))
        .with(Layer::sine(110.0 * k).slide(5.0, -10.0, 0.08, 1.5).perc(0.001, 0.13).amp(0.85))
}

fn hurt(r: &mut Rng) -> Patch {
    let k = j(r, 1.0);
    let len = r.vary(0.22, 0.1);
    Patch::new()
        .with(
            Layer::sq(480.0 * k)
                .duty(0.3, 0.5, len)
                .slide(0.0, -16.0, len, 1.3)
                .env(0.001, len, 0.0, 0.03)
                .hold(0.03)
                .crush(0.0, 11000.0)
                .lp(4500.0, 1500.0, len, 0.9)
                .amp(0.55),
        )
        .with(Layer::saw(240.0 * k).slide(0.0, -16.0, len, 1.3).env(0.001, len, 0.0, 0.03).hold(0.03).lp(3000.0, 800.0, len, 0.8).amp(0.35))
        .with(Layer::new(Wave::Hold, 3200.0 * k).slide(0.0, -18.0, 0.08, 1.0).perc(0.0005, 0.07).amp(0.35))
}

fn death(r: &mut Rng) -> Patch {
    let k = j(r, 0.5);
    let len = r.vary(0.9, 0.08);
    Patch::new()
        .with(Layer::saw(620.0 * k).slide(0.0, -36.0, len, 1.0).vib(8.0, 0.7, 0.1).env(0.005, len * 0.55, 0.0, 0.3).hold(len * 0.3).lp(3500.0, 350.0, len, 1.5).amp(0.55))
        .with(Layer::sq(310.0 * k).duty(0.25, 0.5, len).slide(0.0, -36.0, len, 1.0).vib(8.0, 0.7, 0.1).env(0.005, len * 0.55, 0.0, 0.3).hold(len * 0.3).lp(2500.0, 300.0, len, 1.0).amp(0.35))
        .with(Layer::noise(Wave::Brown).lp(900.0, 120.0, len, 1.0).env(0.01, len, 0.0, 0.2).amp(0.35))
        .rev(0.22)
}

fn boom(r: &mut Rng, scale: f32, bright: f32) -> Patch {
    let k = j(r, 1.5);
    let len = r.vary(1.1, 0.1) * scale;
    Patch::new()
        .with(
            Layer::new(Wave::Hold, 3600.0 * k * bright)
                .slide(0.0, -30.0, len * 0.9, 1.4)
                .lp(5200.0 * bright, 280.0, len * 0.8, 1.6)
                .env(0.001, len, 0.0, 0.15)
                .hold(0.04 * scale)
                .curve(3)
                .drive(1.4)
                .amp(0.85),
        )
        .with(Layer::noise(Wave::Brown).lp(1300.0 * bright, 140.0, len, 1.2).env(0.002, len * 1.25, 0.0, 0.25).curve(2).amp(0.9))
        .with(Layer::sine(68.0 * k).slide(9.0, -12.0, 0.5 * scale, 2.0).env(0.001, len * 0.8, 0.0, 0.2).curve(2).amp(0.95))
        .with(Layer::noise(Wave::White).hp(2200.0, 2200.0, 0.0, 0.7).perc(0.0005, 0.05).curve(3).amp(0.45))
        .rev(0.22)
}

fn explosion(r: &mut Rng) -> Patch {
    boom(r, 1.0, 1.0)
}

fn small_explosion(r: &mut Rng) -> Patch {
    boom(r, 0.45, 1.3).rev(0.14)
}

fn laser(r: &mut Rng) -> Patch {
    let k = j(r, 1.0);
    let len = r.vary(0.16, 0.12);
    Patch::new()
        .with(Layer::sq(1600.0 * k).duty(0.2, 0.5, len).slide(0.0, -24.0, len, 2.0).env(0.001, len, 0.0, 0.02).hold(0.01).amp(0.45))
        .with(Layer::saw(800.0 * k).slide(0.0, -24.0, len, 2.0).perc(0.001, len).lp(6000.0, 2000.0, len, 1.0).amp(0.25))
        .with(Layer::sine(3200.0 * k).slide(0.0, -30.0, len * 0.6, 2.0).fm(0.5, 2.0, 0.0, len).perc(0.001, len * 0.6).amp(0.12))
        .rev(0.08)
        .dly(0.12)
}

fn shoot(r: &mut Rng) -> Patch {
    let k = j(r, 1.0);
    Patch::new()
        .with(Layer::sq(900.0 * k).duty(0.5, 0.2, 0.09).slide(0.0, -22.0, 0.09, 2.0).perc(0.001, 0.1).lp(7000.0, 2500.0, 0.1, 0.8).amp(0.5))
        .with(Layer::noise(Wave::White).hp(1500.0, 1500.0, 0.0, 0.7).perc(0.0005, 0.035).curve(3).amp(0.55))
        .with(Layer::sine(160.0 * k).slide(5.0, -10.0, 0.06, 1.5).perc(0.001, 0.08).amp(0.75))
        .rev(0.06)
}

fn shotgun(r: &mut Rng) -> Patch {
    let k = j(r, 0.8);
    Patch::new()
        .with(Layer::noise(Wave::White).lp(7500.0, 900.0, 0.25, 1.5).perc(0.0005, 0.3).curve(3).drive(1.0).amp(0.9))
        .with(Layer::noise(Wave::Brown).lp(700.0, 200.0, 0.35, 1.0).perc(0.001, 0.4).curve(2).amp(0.8))
        .with(Layer::sine(90.0 * k).slide(10.0, -12.0, 0.15, 2.0).perc(0.001, 0.3).amp(0.9))
        .with(Layer::noise(Wave::White).bp(2600.0, 2600.0, 0.0, 3.0).at(0.42).perc(0.0005, 0.03).amp(0.45))
        .with(Layer::noise(Wave::White).bp(1900.0, 1900.0, 0.0, 3.0).at(0.52).perc(0.0005, 0.035).amp(0.45))
        .rev(0.2)
}

fn click(r: &mut Rng) -> Patch {
    let k = j(r, 0.5);
    Patch::new()
        .with(Layer::sine(1800.0 * k).perc(0.001, 0.014).amp(0.6))
        .with(Layer::noise(Wave::White).hp(4000.0, 4000.0, 0.0, 0.7).perc(0.0008, 0.006).amp(0.3))
}

fn select(r: &mut Rng) -> Patch {
    let k = j(r, 0.1);
    Patch::new()
        .with(Layer::sq(880.0 * k).duty(0.25, 0.25, 0.0).step(0.05, 7.0).env(0.002, 0.07, 0.0, 0.02).hold(0.05).lp(5000.0, 5000.0, 0.0, 0.7).amp(0.35))
        .with(Layer::sine(1760.0 * k).step(0.05, 7.0).env(0.002, 0.07, 0.0, 0.02).hold(0.05).amp(0.15))
        .rev(0.05)
}

fn back(r: &mut Rng) -> Patch {
    let k = j(r, 0.1);
    Patch::new()
        .with(Layer::sq(1174.7 * k).duty(0.25, 0.25, 0.0).step(0.045, -5.0).env(0.002, 0.06, 0.0, 0.02).hold(0.045).lp(4500.0, 4500.0, 0.0, 0.7).amp(0.33))
        .with(Layer::sine(587.3 * k).step(0.045, -5.0).env(0.002, 0.06, 0.0, 0.02).hold(0.045).amp(0.2))
        .rev(0.05)
}

fn win(r: &mut Rng) -> Patch {
    let k = j(r, 0.05);
    let c5 = 523.25 * k;
    let dt = 0.11;
    let mut lead = Layer::saw(c5).unison(2, 6.0, 0.5).env(0.01, 0.4, 0.7, 0.45).gate(1.25).lp(1200.0, 4800.0, 0.12, 1.0).vib(5.5, 0.2, 0.6).amp(0.42);
    let mut harm = Layer::sq(392.0 * k).duty(0.3, 0.3, 0.0).env(0.01, 0.4, 0.6, 0.45).gate(1.25).lp(3500.0, 3500.0, 0.0, 0.7).amp(0.22).pan(-0.3);
    let mut low = Layer::tri(329.63 * k).env(0.01, 0.4, 0.7, 0.45).gate(1.25).amp(0.35).pan(0.3);
    for (i, (a, b, c)) in [(4.0, 5.0, 3.0), (3.0, 4.0, 5.0), (5.0, 3.0, 4.0)].iter().enumerate() {
        let t = dt * (i + 1) as f32;
        lead = lead.step(t, *a);
        harm = harm.step(t, *b);
        low = low.step(t, *c);
    }
    Patch::new()
        .with(lead)
        .with(harm)
        .with(low)
        .with(Layer::sine(65.4 * k).at(dt * 3.0).slide(3.0, 0.0, 0.05, 1.0).perc(0.002, 0.9).amp(0.7))
        .with(Layer::noise(Wave::White).hp(6000.0, 6000.0, 0.0, 0.7).at(dt * 3.0).env(0.002, 1.1, 0.0, 0.1).curve(3).amp(0.12))
        .with(Layer::sine(2093.0 * k).fm(4.0, 3.0, 0.4, 0.4).at(dt * 3.0 + 0.05).step(0.06, 4.0).step(0.12, 3.0).step(0.18, 5.0).env(0.002, 0.6, 0.0, 0.1).hold(0.2).amp(0.1))
        .rev(0.3)
}

fn lose(r: &mut Rng) -> Patch {
    let k = j(r, 0.05);
    let g4 = 392.0 * k;
    let n = |f: f32, at: f32, len: f32| -> Layer {
        Layer::saw(f).unison(2, 8.0, 0.4).at(at).env(0.02, 0.1, 0.8, 0.12).gate(len).lp(450.0, 1700.0, 0.22, 1.5).q_set(2.5).amp(0.5)
    };
    Patch::new()
        .with(n(g4, 0.0, 0.3))
        .with(n(g4 * semis(-1.0), 0.38, 0.3))
        .with(n(g4 * semis(-2.0), 0.76, 0.3))
        .with(n(g4 * semis(-3.0), 1.14, 1.0).vib(5.0, 0.45, 0.35))
        .with(Layer::tri(g4 * semis(-15.0)).at(1.14).env(0.02, 0.3, 0.6, 0.3).gate(1.0).amp(0.4))
        .rev(0.2)
}

trait QSet {
    fn q_set(self, q: f32) -> Self;
}

impl QSet for Layer {
    fn q_set(mut self, q: f32) -> Layer {
        self.q = q;
        self
    }
}

fn whoosh(r: &mut Rng) -> Patch {
    let k = j(r, 2.0);
    let len = r.vary(0.4, 0.15);
    Patch::new()
        .with(Layer::noise(Wave::Pink).bp(380.0 * k, 2600.0 * k, len, 1.0).q_set(1.3).env(len * 0.45, len * 0.55, 0.0, 0.04).curve(2).amp(1.4))
        .with(Layer::noise(Wave::White).bp(1500.0 * k, 6000.0 * k, len, 1.0).q_set(2.0).env(len * 0.5, len * 0.5, 0.0, 0.04).curve(2).amp(0.25))
        .rev(0.05)
}

fn dash(r: &mut Rng) -> Patch {
    let k = j(r, 1.0);
    Patch::new()
        .with(Layer::noise(Wave::Pink).bp(800.0 * k, 4500.0 * k, 0.16, 1.0).q_set(1.2).env(0.03, 0.17, 0.0, 0.03).curve(2).amp(1.4))
        .with(Layer::tri(300.0 * k).slide(0.0, 19.0, 0.1, 1.5).env(0.004, 0.12, 0.0, 0.02).amp(0.22))
        .with(Layer::noise(Wave::White).hp(5000.0, 5000.0, 0.0, 0.7).env(0.02, 0.1, 0.0, 0.02).amp(0.1))
}

fn splash(r: &mut Rng) -> Patch {
    let k = j(r, 1.0);
    let mut p = Patch::new()
        .with(Layer::noise(Wave::White).lp(7500.0, 1400.0, 0.5, 1.4).env(0.003, 0.6, 0.0, 0.1).curve(3).amp(0.75))
        .with(Layer::noise(Wave::Pink).bp(2600.0, 1800.0, 0.5, 1.0).q_set(1.5).trem(r.range(17.0, 26.0), 0.8).env(0.02, 0.55, 0.0, 0.1).amp(0.55))
        .with(Layer::sine(170.0 * k).slide(-5.0, 7.0, 0.05, 1.0).perc(0.001, 0.12).amp(0.55));
    for i in 0..3 {
        let f = r.range(420.0, 900.0);
        p = p.with(Layer::sine(f).slide(0.0, r.range(8.0, 14.0), 0.05, 1.0).at(0.06 + i as f32 * r.range(0.06, 0.11)).perc(0.002, 0.06).amp(0.22).pan(r.bi() * 0.5));
    }
    p.rev(0.12)
}

fn bounce(r: &mut Rng) -> Patch {
    let k = j(r, 1.0);
    Patch::new()
        .with(Layer::sine(140.0 * k).slide(0.0, 12.0, 0.08, 1.5).perc(0.001, 0.15).amp(0.95))
        .with(Layer::tri(280.0 * k).slide(0.0, 12.0, 0.08, 1.5).perc(0.001, 0.1).amp(0.3))
        .with(Layer::noise(Wave::Brown).lp(700.0, 300.0, 0.04, 0.7).perc(0.001, 0.04).amp(0.45))
}

fn boing(r: &mut Rng) -> Patch {
    let k = j(r, 1.0);
    Patch::new()
        .with(Layer::tri(170.0 * k).slide(-7.0, 7.0, 0.35, 0.6).vib(12.0, 1.3, 0.0).env(0.002, 0.5, 0.0, 0.05).hold(0.05).amp(0.75))
        .with(Layer::saw(170.0 * k).slide(-7.0, 7.0, 0.35, 0.6).vib(12.0, 1.3, 0.0).bp(500.0, 2000.0, 0.4, 1.0).q_set(5.0).env(0.002, 0.45, 0.0, 0.05).amp(0.35))
        .rev(0.06)
}

fn boost(r: &mut Rng) -> Patch {
    let k = j(r, 0.8);
    Patch::new()
        .with(Layer::saw(110.0 * k).unison(3, 12.0, 0.8).slide(0.0, 19.0, 0.6, 1.4).lp(400.0, 4200.0, 0.5, 1.0).env(0.02, 0.4, 0.0, 0.2).hold(0.3).amp(0.55))
        .with(Layer::noise(Wave::Pink).bp(500.0, 3200.0, 0.6, 1.0).env(0.05, 0.6, 0.0, 0.1).amp(0.9))
        .with(Layer::sine(55.0 * k).slide(0.0, 12.0, 0.5, 1.0).env(0.01, 0.5, 0.0, 0.1).amp(0.5))
        .rev(0.15)
}

fn countdown(_r: &mut Rng) -> Patch {
    Patch::new()
        .with(Layer::sq(880.0).duty(0.5, 0.5, 0.0).env(0.002, 0.05, 0.7, 0.05).gate(0.17).lp(5000.0, 5000.0, 0.0, 0.7).amp(0.35))
        .with(Layer::sine(880.0).env(0.002, 0.05, 0.8, 0.06).gate(0.17).amp(0.35))
        .rev(0.08)
}

fn go(_r: &mut Rng) -> Patch {
    Patch::new()
        .with(Layer::sq(1760.0).duty(0.5, 0.5, 0.0).env(0.002, 0.1, 0.6, 0.15).gate(0.5).lp(6000.0, 6000.0, 0.0, 0.7).amp(0.3))
        .with(Layer::sine(1760.0).env(0.002, 0.1, 0.7, 0.2).gate(0.5).vib(6.0, 0.1, 0.25).amp(0.3))
        .with(Layer::sine(880.0).env(0.002, 0.1, 0.6, 0.2).gate(0.5).amp(0.25))
        .rev(0.12)
}

fn alarm(_r: &mut Rng) -> Patch {
    Patch::new()
        .with(Layer::sq(830.0).duty(0.5, 0.5, 0.0).retrig(0.26).step(0.13, -4.0).env(0.005, 0.0, 1.0, 0.06).gate(1.04).lp(3200.0, 3200.0, 0.0, 0.7).amp(0.32))
        .with(Layer::saw(830.0).retrig(0.26).step(0.13, -4.0).env(0.005, 0.0, 1.0, 0.06).gate(1.04).lp(2500.0, 2500.0, 0.0, 0.7).amp(0.2))
        .rev(0.1)
}

fn magic(r: &mut Rng) -> Patch {
    let k = j(r, 0.4);
    let scale = [0.0f32, 2.0, 4.0, 7.0, 9.0, 12.0, 14.0, 16.0];
    let start = r.below(3);
    let mut p = Patch::new();
    for i in 0..4 {
        let s = scale[start + i + r.below(2)];
        p = p.with(
            Layer::sine(1046.5 * k * semis(s))
                .fm(3.5, 4.0, 0.2, 0.3)
                .at(i as f32 * 0.065)
                .perc(0.002, 0.55)
                .curve(3)
                .amp(0.22)
                .pan(r.bi() * 0.6),
        );
    }
    p.with(Layer::noise(Wave::White).bp(4500.0, 9000.0, 0.6, 1.0).q_set(2.0).trem(17.0, 0.7).env(0.06, 0.55, 0.0, 0.1).amp(0.35))
        .with(Layer::sine(523.25 * k).slide(0.0, 12.0, 0.3, 1.0).env(0.03, 0.4, 0.0, 0.1).amp(0.12))
        .rev(0.45)
        .dly(0.18)
}

fn creak(r: &mut Rng, len: f32) -> Layer {
    let k = j(r, 1.5);
    Layer::saw(92.0 * k)
        .slide(0.0, 5.0, len, 1.0)
        .vib(23.0, 0.9, 0.0)
        .bp(850.0 * k, 1300.0 * k, len, 1.0)
        .q_set(4.0)
        .env(0.04, len * 0.4, 0.0, 0.05)
        .hold(len * 0.5)
        .trem(29.0, 0.55)
        .amp(0.9)
}

fn door(r: &mut Rng) -> Patch {
    let c = creak(r, 0.45);
    Patch::new()
        .with(c)
        .with(Layer::sine(82.0).slide(5.0, -3.0, 0.05, 1.0).at(0.5).perc(0.001, 0.25).amp(0.9))
        .with(Layer::noise(Wave::Brown).lp(900.0, 400.0, 0.1, 0.7).at(0.5).perc(0.001, 0.14).amp(0.75))
        .with(Layer::noise(Wave::White).bp(3000.0, 3000.0, 0.0, 3.0).at(0.53).perc(0.0005, 0.02).amp(0.3))
        .rev(0.15)
}

fn chest(r: &mut Rng) -> Patch {
    let c = creak(r, 0.25);
    let k = j(r, 0.2);
    let mut p = Patch::new()
        .with(c)
        .with(Layer::sine(110.0).slide(4.0, -2.0, 0.05, 1.0).at(0.27).perc(0.001, 0.18).amp(0.8))
        .with(Layer::noise(Wave::Brown).lp(1100.0, 500.0, 0.1, 0.7).at(0.27).perc(0.001, 0.1).amp(0.6));
    for (i, s) in [0.0f32, 4.0, 7.0].iter().enumerate() {
        p = p.with(Layer::sine(1318.5 * k * semis(*s)).fm(4.0, 2.5, 0.2, 0.3).at(0.33 + i as f32 * 0.06).perc(0.002, 0.6).curve(3).amp(0.24).pan(-0.3 + i as f32 * 0.3));
    }
    p.rev(0.3)
}

fn tok(f: f32, at: f32, amp: f32) -> [Layer; 2] {
    [
        Layer::sine(f).slide(5.0, 0.0, 0.015, 1.0).at(at).perc(0.0005, 0.06).curve(3).amp(amp),
        Layer::noise(Wave::White).bp(f * 4.2, f * 4.2, 0.0, 2.0).at(at).perc(0.0003, 0.02).curve(3).amp(amp * 0.6),
    ]
}

fn build(r: &mut Rng) -> Patch {
    let k = j(r, 0.8);
    let [a, b] = tok(430.0 * k, 0.0, 0.7);
    let [c, e] = tok(520.0 * k, 0.11, 0.65);
    Patch::new()
        .with(a)
        .with(b)
        .with(c)
        .with(e)
        .with(Layer::sine(140.0 * k).perc(0.001, 0.1).amp(0.5))
        .with(Layer::sine(1568.0 * k).fm(4.0, 2.0, 0.0, 0.3).at(0.2).perc(0.002, 0.35).curve(3).amp(0.14))
        .rev(0.1)
}

fn place(r: &mut Rng) -> Patch {
    let k = j(r, 1.0);
    let [a, b] = tok(380.0 * k, 0.0, 0.8);
    Patch::new()
        .with(a)
        .with(b)
        .with(Layer::sine(120.0 * k).slide(4.0, -2.0, 0.04, 1.0).perc(0.001, 0.09).amp(0.7))
        .with(Layer::noise(Wave::Brown).lp(900.0, 400.0, 0.05, 0.7).perc(0.001, 0.05).amp(0.35))
        .rev(0.06)
}

fn harvest(r: &mut Rng) -> Patch {
    let k = j(r, 1.0);
    Patch::new()
        .with(Layer::noise(Wave::Pink).bp(1500.0 * k, 4200.0 * k, 0.12, 1.0).q_set(1.4).env(0.03, 0.1, 0.0, 0.02).amp(1.0))
        .with(Layer::sine(520.0 * k).slide(0.0, 11.0, 0.03, 1.0).at(0.08).perc(0.001, 0.07).amp(0.5))
        .with(Layer::sine(1760.0 * k).fm(4.0, 1.5, 0.0, 0.2).at(0.11).perc(0.002, 0.25).curve(3).amp(0.12))
        .rev(0.08)
}

fn water_pour(r: &mut Rng) -> Patch {
    let k = j(r, 1.0);
    Patch::new()
        .with(Layer::noise(Wave::White).bp(320.0 * k, 1150.0 * k, 1.0, 1.0).q_set(6.0).trem(r.range(14.0, 19.0), 0.5).env(0.08, 0.0, 1.0, 0.25).gate(0.95).amp(1.6))
        .with(Layer::noise(Wave::Pink).lp(1600.0, 1600.0, 0.0, 0.7).trem(9.0, 0.4).env(0.1, 0.0, 1.0, 0.25).gate(0.95).amp(0.35))
        .with(Layer::sine(520.0 * k).slide(0.0, 12.0, 0.05, 1.0).retrig(0.083).env(0.05, 0.0, 1.0, 0.2).gate(0.95).amp(0.06))
        .rev(0.1)
}

fn plant(r: &mut Rng) -> Patch {
    let k = j(r, 1.0);
    Patch::new()
        .with(Layer::noise(Wave::Brown).lp(800.0, 400.0, 0.05, 0.7).perc(0.002, 0.06).amp(0.9))
        .with(Layer::noise(Wave::Pink).bp(1200.0, 900.0, 0.05, 1.0).perc(0.002, 0.04).amp(0.3))
        .with(Layer::sine(300.0 * k).slide(0.0, 12.0, 0.06, 1.0).at(0.06).perc(0.002, 0.09).amp(0.45))
        .rev(0.06)
}

fn swing(r: &mut Rng) -> Patch {
    let k = j(r, 1.5);
    let len = r.vary(0.17, 0.12);
    Patch::new()
        .with(Layer::noise(Wave::Pink).bp(1000.0 * k, 3800.0 * k, len, 1.0).q_set(1.6).env(len * 0.4, len * 0.6, 0.0, 0.03).amp(1.5))
        .with(Layer::sine(1200.0 * k).slide(0.0, 9.0, len, 1.0).env(len * 0.4, len * 0.6, 0.0, 0.02).amp(0.05))
}

fn bow(r: &mut Rng) -> Patch {
    let k = j(r, 0.8);
    Patch::new()
        .with(Layer::saw(165.0 * k).lp(4200.0, 380.0, 0.16, 3.0).perc(0.001, 0.22).amp(0.5))
        .with(Layer::tri(330.0 * k).perc(0.001, 0.12).amp(0.22))
        .with(Layer::noise(Wave::Pink).bp(2000.0, 5200.0, 0.15, 1.0).q_set(1.5).at(0.04).env(0.04, 0.12, 0.0, 0.02).amp(0.9))
        .rev(0.06)
}

fn cannon(r: &mut Rng) -> Patch {
    let k = j(r, 1.0);
    Patch::new()
        .with(Layer::noise(Wave::White).hp(1000.0, 1000.0, 0.0, 0.7).perc(0.0005, 0.04).curve(3).amp(0.8))
        .with(Layer::sine(55.0 * k).slide(12.0, -5.0, 0.25, 2.0).env(0.001, 1.0, 0.0, 0.2).curve(2).amp(1.0))
        .with(Layer::noise(Wave::Brown).lp(2600.0, 120.0, 0.8, 1.5).env(0.001, 1.0, 0.0, 0.2).curve(3).drive(1.0).amp(1.0))
        .with(Layer::new(Wave::Hold, 1800.0 * k).slide(0.0, -24.0, 0.8, 1.2).lp(2200.0, 300.0, 0.8, 1.0).env(0.001, 0.8, 0.0, 0.15).curve(3).amp(0.45))
        .rev(0.28)
}

fn enemy_die(r: &mut Rng) -> Patch {
    let k = j(r, 1.0);
    Patch::new()
        .with(Layer::sq(700.0 * k).slide(0.0, -30.0, 0.3, 1.2).duty(0.5, 0.125, 0.3).env(0.001, 0.3, 0.0, 0.03).crush(6.0, 9000.0).amp(0.4))
        .with(Layer::noise(Wave::Pink).bp(1600.0, 600.0, 0.3, 1.0).perc(0.001, 0.3).curve(3).amp(0.6))
        .with(Layer::sine(900.0 * k).slide(0.0, -19.0, 0.06, 1.5).perc(0.001, 0.08).amp(0.4))
        .rev(0.1)
}

fn level_up(r: &mut Rng) -> Patch {
    let k = j(r, 0.1);
    let dt = 0.06;
    let mut lead = Layer::sq(523.25 * k).duty(0.5, 0.25, 0.3).env(0.002, 0.25, 0.0, 0.05).hold(dt * 5.0).lp(7000.0, 7000.0, 0.0, 0.7).amp(0.34);
    let mut low = Layer::tri(261.63 * k).env(0.002, 0.25, 0.0, 0.05).hold(dt * 5.0).amp(0.38);
    for (i, s) in [4.0, 3.0, 5.0, 4.0, 3.0].iter().enumerate() {
        lead = lead.step(dt * (i + 1) as f32, *s);
        low = low.step(dt * (i + 1) as f32, *s);
    }
    let t = dt * 6.0;
    let mut p = Patch::new().with(lead).with(low);
    for (i, s) in [0.0f32, 4.0, 7.0].iter().enumerate() {
        p = p.with(Layer::sine(1046.5 * k * semis(*s)).fm(2.0, 2.5, 0.3, 0.5).at(t).env(0.004, 0.9, 0.0, 0.2).curve(3).vib(5.0, 0.08, 0.3).amp(0.25).pan(-0.4 + i as f32 * 0.4));
    }
    p.with(Layer::noise(Wave::White).bp(6000.0, 9000.0, 0.8, 1.0).q_set(1.5).trem(15.0, 0.6).at(t).env(0.03, 0.8, 0.0, 0.1).amp(0.25)).rev(0.32).dly(0.1)
}

fn ui_hover(r: &mut Rng) -> Patch {
    let k = j(r, 0.3);
    Patch::new()
        .with(Layer::sine(2400.0 * k).perc(0.001, 0.022).amp(0.35))
        .with(Layer::tri(1200.0 * k).perc(0.001, 0.018).amp(0.15))
}

fn error(_r: &mut Rng) -> Patch {
    let n = |at: f32| -> [Layer; 2] {
        [
            Layer::sq(155.0).duty(0.5, 0.5, 0.0).at(at).env(0.003, 0.0, 1.0, 0.02).gate(0.085).lp(2200.0, 2200.0, 0.0, 0.7).amp(0.4),
            Layer::saw(158.0).at(at).env(0.003, 0.0, 1.0, 0.02).gate(0.085).lp(1800.0, 1800.0, 0.0, 0.7).amp(0.3),
        ]
    };
    let [a, b] = n(0.0);
    let [c, e] = n(0.12);
    Patch::new().with(a).with(b).with(c).with(e)
}

fn pop(r: &mut Rng) -> Patch {
    let k = j(r, 1.5);
    Patch::new()
        .with(Layer::sine(420.0 * k).slide(0.0, 17.0, 0.03, 1.0).perc(0.001, 0.055).amp(0.8))
        .with(Layer::noise(Wave::White).bp(2500.0 * k, 2500.0 * k, 0.0, 1.5).perc(0.0003, 0.012).amp(0.35))
}

fn punch(r: &mut Rng) -> Patch {
    let k = j(r, 1.2);
    Patch::new()
        .with(Layer::sine(95.0 * k).slide(9.0, -5.0, 0.06, 2.0).perc(0.001, 0.16).amp(1.0))
        .with(Layer::noise(Wave::Brown).lp(2400.0, 500.0, 0.08, 1.0).perc(0.0005, 0.1).curve(3).drive(0.8).amp(0.9))
        .with(Layer::noise(Wave::White).bp(r.vary(1800.0, 0.2), 1200.0, 0.03, 1.2).perc(0.0004, 0.03).curve(3).amp(0.45))
}

fn throw(r: &mut Rng) -> Patch {
    let k = j(r, 1.2);
    Patch::new()
        .with(Layer::noise(Wave::Pink).bp(700.0 * k, 2600.0 * k, 0.22, 1.0).q_set(1.4).env(0.08, 0.16, 0.0, 0.03).amp(1.3))
        .with(Layer::tri(220.0 * k).slide(0.0, 7.0, 0.15, 1.0).env(0.02, 0.12, 0.0, 0.02).amp(0.08))
}

fn unlock(r: &mut Rng) -> Patch {
    let k = j(r, 0.2);
    let [a, b] = tok(900.0 * k, 0.0, 0.5);
    let mut p = Patch::new().with(a).with(b).with(Layer::noise(Wave::White).bp(4200.0, 4200.0, 0.0, 3.0).at(0.07).perc(0.0004, 0.02).amp(0.4));
    for (i, s) in [0.0f32, 7.0, 12.0].iter().enumerate() {
        p = p.with(Layer::sine(783.99 * k * semis(*s)).fm(3.0, 2.0, 0.2, 0.4).at(0.12 + i as f32 * 0.07).perc(0.002, 0.5).curve(3).amp(0.26).pan(-0.3 + i as f32 * 0.3));
    }
    p.rev(0.25)
}

fn checkpoint(r: &mut Rng) -> Patch {
    let k = j(r, 0.05);
    let mut p = Patch::new();
    for (i, s) in [0.0f32, 4.0, 7.0, 12.0].iter().enumerate() {
        p = p.with(
            Layer::sq(659.25 * k * semis(*s))
                .duty(0.25, 0.25, 0.0)
                .at(i as f32 * 0.07)
                .env(0.002, 0.25, 0.0, 0.05)
                .hold(if i == 3 { 0.15 } else { 0.03 })
                .lp(5000.0, 5000.0, 0.0, 0.7)
                .amp(0.3),
        );
    }
    p.with(Layer::sine(2637.0 * k).fm(4.0, 2.0, 0.2, 0.4).at(0.21).perc(0.002, 0.5).curve(3).amp(0.12)).rev(0.2).dly(0.12)
}

fn tick(r: &mut Rng) -> Patch {
    let k = j(r, 0.3);
    Patch::new()
        .with(Layer::sine(3000.0 * k).perc(0.0004, 0.008).amp(0.5))
        .with(Layer::noise(Wave::White).bp(6000.0, 6000.0, 0.0, 2.0).perc(0.0003, 0.005).amp(0.35))
}
