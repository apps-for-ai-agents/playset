use crate::synth::{Layer, Patch, Wave};

pub fn none() -> Patch {
    Patch::new()
}

pub fn pulse_lead() -> Patch {
    Patch::new()
        .with(Layer::sq(1.0).duty(0.25, 0.25, 0.0).env(0.006, 0.25, 0.65, 0.09).vib(5.5, 0.12, 0.22).lp(6.0, 6.0, 0.0, 0.7).track().amp(0.5))
        .with(Layer::saw(1.0).unison(2, 8.0, 0.5).env(0.006, 0.25, 0.6, 0.09).vib(5.5, 0.12, 0.22).lp(9.0, 4.0, 0.25, 0.8).track().amp(0.3))
        .rev(0.18)
        .dly(0.14)
}

pub fn chip_lead() -> Patch {
    Patch::new().with(Layer::sq(1.0).duty(0.25, 0.25, 0.0).env(0.002, 0.12, 0.7, 0.03).vib(6.0, 0.18, 0.25).amp(0.5)).dly(0.08)
}

pub fn chip_harm() -> Patch {
    Patch::new().with(Layer::sq(1.0).duty(0.125, 0.125, 0.0).env(0.001, 0.04, 0.6, 0.01).amp(0.45))
}

pub fn chip_tri() -> Patch {
    Patch::new().with(Layer::tri(1.0).env(0.002, 0.0, 1.0, 0.012).amp(0.9))
}

pub fn chip_counter() -> Patch {
    Patch::new().with(Layer::sq(1.0).duty(0.5, 0.5, 0.0).env(0.002, 0.12, 0.6, 0.03).vib(6.0, 0.15, 0.25).amp(0.35)).dly(0.1)
}

pub fn saw_lead() -> Patch {
    Patch::new()
        .with(Layer::saw(1.0).unison(2, 11.0, 0.7).env(0.006, 0.3, 0.7, 0.1).lp(10.0, 5.0, 0.3, 1.0).track().vib(5.5, 0.14, 0.25).drive(0.4).amp(0.55))
        .with(Layer::sq(0.5).duty(0.5, 0.5, 0.0).env(0.006, 0.3, 0.6, 0.1).lp(5.0, 5.0, 0.0, 0.7).track().amp(0.22))
        .rev(0.16)
        .dly(0.16)
}

pub fn dist_lead() -> Patch {
    Patch::new()
        .with(Layer::saw(1.0).unison(3, 14.0, 0.8).env(0.004, 0.2, 0.8, 0.08).lp(4200.0, 2600.0, 0.3, 1.2).drive(2.2).vib(6.0, 0.18, 0.2).amp(0.5))
        .with(Layer::sq(0.5).duty(0.3, 0.3, 0.0).env(0.004, 0.2, 0.8, 0.08).lp(1800.0, 1800.0, 0.0, 0.7).drive(1.0).amp(0.25))
        .rev(0.14)
        .dly(0.12)
}

pub fn supersaw_pad() -> Patch {
    Patch::new().with(Layer::saw(1.0).unison(3, 17.0, 1.0).env(0.08, 0.4, 0.75, 0.35).lp(2600.0, 2600.0, 0.0, 0.8).amp(0.45)).rev(0.3)
}

pub fn stab() -> Patch {
    Patch::new()
        .with(Layer::saw(1.0).unison(3, 14.0, 0.9).env(0.003, 0.18, 0.0, 0.06).lp(5200.0, 1200.0, 0.18, 1.5).cut_curve(2.0).amp(0.55))
        .with(Layer::sq(1.0).duty(0.4, 0.4, 0.0).env(0.003, 0.14, 0.0, 0.05).lp(3000.0, 3000.0, 0.0, 0.7).amp(0.18))
        .rev(0.2)
        .dly(0.1)
}

pub fn brass() -> Patch {
    Patch::new()
        .with(Layer::saw(1.0).unison(2, 7.0, 0.6).env(0.035, 0.3, 0.8, 0.2).lp(1.5, 7.0, 0.12, 1.0).track().vib(5.0, 0.12, 0.35).amp(0.55))
        .with(Layer::saw(0.5).env(0.04, 0.3, 0.8, 0.2).lp(3.0, 3.0, 0.0, 0.7).track().amp(0.2))
        .rev(0.35)
}

pub fn strings() -> Patch {
    Patch::new()
        .with(Layer::saw(1.0).unison(3, 12.0, 1.0).env(0.3, 0.5, 0.85, 0.6).lp(2600.0, 2600.0, 0.0, 0.8).vib(5.0, 0.06, 0.3).amp(0.45))
        .with(Layer::tri(0.5).env(0.35, 0.5, 0.8, 0.6).amp(0.2))
        .rev(0.45)
}

pub fn spiccato() -> Patch {
    Patch::new()
        .with(Layer::saw(1.0).unison(2, 9.0, 0.8).env(0.006, 0.11, 0.15, 0.08).lp(2400.0, 1400.0, 0.12, 1.0).amp(0.55))
        .rev(0.35)
}

pub fn choir() -> Patch {
    Patch::new()
        .with(Layer::saw(1.0).unison(3, 10.0, 1.0).env(0.35, 0.4, 0.85, 0.6).bp(720.0, 720.0, 0.0, 2.5).vib(5.0, 0.1, 0.4).amp(1.1))
        .with(Layer::saw(1.0).unison(2, 8.0, 0.6).env(0.35, 0.4, 0.85, 0.6).bp(1180.0, 1180.0, 0.0, 3.5).vib(5.0, 0.1, 0.4).amp(0.6))
        .with(Layer::sine(1.0).env(0.35, 0.4, 0.85, 0.6).amp(0.25))
        .rev(0.5)
}

pub fn epiano() -> Patch {
    Patch::new()
        .with(Layer::sine(1.0).fm(1.0, 1.8, 0.35, 0.9).env(0.002, 1.6, 0.25, 0.3).curve(2).trem(4.5, 0.18).amp(0.6))
        .with(Layer::sine(14.0).perc(0.001, 0.08).curve(3).amp(0.05))
        .with(Layer::sine(2.0).env(0.002, 0.7, 0.1, 0.2).amp(0.08))
        .rev(0.25)
}

pub fn bell() -> Patch {
    Patch::new()
        .with(Layer::sine(1.0).fm(3.5, 2.6, 0.15, 1.0).env(0.002, 1.6, 0.0, 0.3).curve(3).amp(0.5))
        .with(Layer::sine(2.0).env(0.002, 0.8, 0.0, 0.2).curve(3).amp(0.12))
        .rev(0.45)
        .dly(0.18)
}

pub fn celesta() -> Patch {
    Patch::new()
        .with(Layer::sine(1.0).fm(4.0, 2.2, 0.0, 0.5).env(0.001, 1.1, 0.0, 0.2).curve(3).amp(0.45))
        .with(Layer::sine(3.0).perc(0.001, 0.3).curve(3).amp(0.08))
        .rev(0.45)
        .dly(0.15)
}

pub fn marimba() -> Patch {
    Patch::new()
        .with(Layer::sine(1.0).env(0.001, 0.55, 0.0, 0.08).curve(3).amp(0.6))
        .with(Layer::sine(4.0).env(0.001, 0.12, 0.0, 0.03).curve(3).amp(0.2))
        .with(Layer::sine(9.9).perc(0.0008, 0.03).curve(3).amp(0.05))
        .rev(0.2)
}

pub fn flute() -> Patch {
    Patch::new()
        .with(Layer::sine(1.0).env(0.05, 0.3, 0.8, 0.12).vib(5.0, 0.13, 0.3).trem(5.0, 0.06).amp(0.55))
        .with(Layer::tri(1.0).env(0.06, 0.3, 0.7, 0.12).vib(5.0, 0.13, 0.3).lp(4.0, 4.0, 0.0, 0.7).track().amp(0.25))
        .with(Layer::sine(2.0).env(0.06, 0.3, 0.6, 0.12).vib(5.0, 0.13, 0.3).amp(0.07))
        .with(Layer::noise(Wave::Pink).bp(2.0, 2.0, 0.0, 1.5).track().env(0.04, 0.15, 0.25, 0.1).amp(0.08))
        .rev(0.3)
        .dly(0.12)
}

pub fn mellow_lead() -> Patch {
    Patch::new()
        .with(Layer::tri(1.0).env(0.012, 0.4, 0.6, 0.15).lp(3.0, 3.0, 0.0, 0.7).track().vib(4.5, 0.1, 0.3).amp(0.55))
        .with(Layer::sine(1.0).env(0.012, 0.4, 0.6, 0.15).amp(0.35))
        .rev(0.3)
        .dly(0.2)
}

pub fn pluck() -> Patch {
    Patch::new()
        .with(Layer::saw(1.0).env(0.002, 0.45, 0.0, 0.08).curve(3).lp(9.0, 1.2, 0.18, 2.5).track().amp(0.5))
        .with(Layer::tri(1.0).env(0.002, 0.35, 0.0, 0.06).curve(3).amp(0.3))
        .rev(0.25)
        .dly(0.12)
}

pub fn harp() -> Patch {
    Patch::new()
        .with(Layer::tri(1.0).env(0.002, 1.3, 0.0, 0.2).curve(3).amp(0.5))
        .with(Layer::sine(2.0).env(0.002, 0.6, 0.0, 0.1).curve(3).amp(0.18))
        .with(Layer::saw(1.0).env(0.002, 0.2, 0.0, 0.05).curve(3).lp(6.0, 1.5, 0.15, 0.8).track().amp(0.12))
        .rev(0.45)
}

pub fn organ() -> Patch {
    Patch::new()
        .with(Layer::sine(1.0).env(0.012, 0.1, 0.9, 0.1).trem(6.2, 0.12).amp(0.45))
        .with(Layer::sine(2.0).env(0.012, 0.1, 0.9, 0.1).trem(6.6, 0.12).amp(0.3))
        .with(Layer::sine(3.0).env(0.012, 0.1, 0.9, 0.1).amp(0.14))
        .with(Layer::sq(1.0).duty(0.5, 0.5, 0.0).env(0.012, 0.1, 0.9, 0.1).lp(1500.0, 1500.0, 0.0, 0.7).amp(0.08))
        .rev(0.4)
}

pub fn theremin() -> Patch {
    Patch::new()
        .with(Layer::sine(1.0).env(0.09, 0.3, 0.9, 0.3).vib(5.6, 0.38, 0.12).amp(0.6))
        .with(Layer::tri(1.0).env(0.09, 0.3, 0.9, 0.3).vib(5.6, 0.38, 0.12).lp(2.5, 2.5, 0.0, 0.7).track().amp(0.15))
        .rev(0.5)
        .dly(0.2)
}

pub fn soft_pad() -> Patch {
    Patch::new()
        .with(Layer::tri(1.0).unison(3, 9.0, 1.0).env(0.5, 0.6, 0.85, 0.9).amp(0.45))
        .with(Layer::saw(1.0).unison(2, 13.0, 1.0).env(0.6, 0.6, 0.8, 0.9).lp(1100.0, 1100.0, 0.0, 0.7).amp(0.2))
        .rev(0.5)
}

pub fn warm_pad() -> Patch {
    Patch::new()
        .with(Layer::saw(1.0).unison(3, 14.0, 1.0).env(0.7, 0.8, 0.85, 1.2).lp(700.0, 1500.0, 1.5, 0.8).amp(0.45))
        .with(Layer::sine(1.0).env(0.6, 0.6, 0.85, 1.2).amp(0.25))
        .rev(0.55)
}

pub fn dark_pad() -> Patch {
    Patch::new()
        .with(Layer::saw(1.0).unison(3, 16.0, 1.0).env(0.6, 0.8, 0.85, 1.0).lp(650.0, 650.0, 0.0, 1.2).amp(0.55))
        .with(Layer::sq(0.5).duty(0.5, 0.5, 0.0).env(0.6, 0.8, 0.85, 1.0).lp(400.0, 400.0, 0.0, 0.7).amp(0.2))
        .rev(0.5)
}

pub fn pizz() -> Patch {
    Patch::new()
        .with(Layer::saw(1.0).unison(2, 6.0, 0.6).env(0.002, 0.18, 0.0, 0.05).curve(3).lp(6.0, 1.0, 0.1, 1.0).track().amp(0.55))
        .with(Layer::tri(1.0).env(0.002, 0.15, 0.0, 0.05).curve(3).amp(0.25))
        .rev(0.4)
}

pub fn sub_bass() -> Patch {
    Patch::new()
        .with(Layer::sine(1.0).env(0.01, 0.3, 0.9, 0.12).amp(0.8))
        .with(Layer::tri(1.0).env(0.01, 0.3, 0.8, 0.12).lp(600.0, 600.0, 0.0, 0.7).amp(0.3))
}

pub fn round_bass() -> Patch {
    Patch::new()
        .with(Layer::sine(1.0).env(0.004, 0.4, 0.7, 0.08).amp(0.75))
        .with(Layer::saw(1.0).env(0.004, 0.25, 0.4, 0.08).lp(900.0, 350.0, 0.2, 0.9).amp(0.35))
}

pub fn upright() -> Patch {
    Patch::new()
        .with(Layer::tri(1.0).env(0.003, 0.5, 0.25, 0.08).curve(3).lp(900.0, 500.0, 0.3, 0.7).amp(0.75))
        .with(Layer::sine(1.0).env(0.003, 0.6, 0.3, 0.08).amp(0.45))
        .with(Layer::noise(Wave::Pink).bp(4.0, 4.0, 0.0, 1.0).track().perc(0.001, 0.025).amp(0.08))
}

pub fn saw_bass() -> Patch {
    Patch::new()
        .with(Layer::saw(1.0).env(0.003, 0.2, 0.6, 0.06).lp(7.0, 2.5, 0.15, 1.3).track().drive(0.6).amp(0.5))
        .with(Layer::sine(1.0).env(0.003, 0.2, 0.8, 0.06).amp(0.55))
}

pub fn dist_bass() -> Patch {
    Patch::new()
        .with(Layer::saw(1.0).unison(2, 9.0, 0.2).env(0.002, 0.12, 0.7, 0.05).lp(1500.0, 700.0, 0.12, 1.2).drive(2.0).amp(0.45))
        .with(Layer::sine(1.0).env(0.002, 0.12, 0.85, 0.05).amp(0.55))
}

pub fn dark_bass() -> Patch {
    Patch::new()
        .with(Layer::saw(1.0).env(0.004, 0.2, 0.5, 0.08).lp(500.0, 250.0, 0.2, 1.4).amp(0.6))
        .with(Layer::sine(1.0).env(0.004, 0.2, 0.8, 0.08).amp(0.5))
}

pub fn kick_el() -> Patch {
    Patch::new()
        .with(Layer::sine(52.0).slide(24.0, 0.0, 0.05, 2.0).env(0.001, 0.38, 0.0, 0.02).curve(2).drive(0.3).amp(1.0))
        .with(Layer::noise(Wave::White).hp(3000.0, 3000.0, 0.0, 0.7).perc(0.0003, 0.006).amp(0.35))
}

pub fn kick_soft() -> Patch {
    Patch::new().with(Layer::sine(62.0).slide(12.0, 0.0, 0.04, 2.0).env(0.002, 0.24, 0.0, 0.02).curve(2).amp(0.9))
}

pub fn kick_boom() -> Patch {
    Patch::new()
        .with(Layer::sine(49.0).slide(14.0, 0.0, 0.06, 2.0).env(0.002, 0.55, 0.0, 0.03).curve(2).amp(1.0))
        .with(Layer::tri(98.0).slide(12.0, 0.0, 0.03, 2.0).perc(0.001, 0.05).lp(800.0, 800.0, 0.0, 0.7).amp(0.3))
}

pub fn kick_chip() -> Patch {
    Patch::new()
        .with(Layer::tri(70.0).slide(24.0, 0.0, 0.05, 1.5).env(0.001, 0.12, 0.0, 0.01).amp(1.0))
        .with(Layer::new(Wave::Lfsr, 3000.0).perc(0.0005, 0.015).amp(0.25))
}

pub fn kick_heavy() -> Patch {
    Patch::new()
        .with(Layer::sine(54.0).slide(30.0, 0.0, 0.04, 2.0).env(0.001, 0.3, 0.0, 0.02).curve(2).drive(1.0).amp(1.0))
        .with(Layer::noise(Wave::White).bp(3500.0, 3500.0, 0.0, 1.0).perc(0.0003, 0.008).amp(0.5))
}

pub fn taiko() -> Patch {
    Patch::new()
        .with(Layer::sine(72.0).slide(9.0, 0.0, 0.05, 2.0).env(0.002, 0.75, 0.0, 0.05).curve(2).drive(0.4).amp(1.0))
        .with(Layer::noise(Wave::Brown).lp(600.0, 300.0, 0.1, 0.8).perc(0.001, 0.13).amp(0.7))
        .rev(0.35)
}

pub fn snare_el() -> Patch {
    Patch::new()
        .with(Layer::tri(185.0).slide(7.0, 0.0, 0.03, 1.5).perc(0.001, 0.1).amp(0.55))
        .with(Layer::noise(Wave::White).bp(3200.0, 2000.0, 0.12, 0.7).perc(0.0008, 0.18).curve(3).amp(0.8))
        .rev(0.18)
}

pub fn clap() -> Patch {
    let b = |t: f32| Layer::noise(Wave::White).bp(1150.0, 1150.0, 0.0, 1.4).at(t).perc(0.0005, 0.009).amp(0.9);
    Patch::new()
        .with(b(0.0))
        .with(b(0.011))
        .with(b(0.022))
        .with(Layer::noise(Wave::White).bp(1250.0, 1000.0, 0.15, 1.2).at(0.032).perc(0.001, 0.15).curve(3).amp(0.9))
        .rev(0.25)
}

pub fn snare_soft() -> Patch {
    Patch::new()
        .with(Layer::noise(Wave::Pink).lp(4200.0, 2500.0, 0.2, 0.7).env(0.008, 0.2, 0.0, 0.03).curve(2).amp(0.7))
        .with(Layer::tri(200.0).perc(0.002, 0.06).amp(0.25))
        .rev(0.2)
}

pub fn snare_chip() -> Patch {
    Patch::new()
        .with(Layer::new(Wave::Lfsr, 450.0).perc(0.0005, 0.14).curve(2).amp(0.7))
        .with(Layer::tri(230.0).slide(5.0, -5.0, 0.04, 1.0).perc(0.001, 0.05).amp(0.4))
}

pub fn snare_lofi() -> Patch {
    Patch::new()
        .with(Layer::noise(Wave::White).bp(1900.0, 1500.0, 0.1, 0.8).perc(0.001, 0.16).curve(3).crush(7.0, 14000.0).amp(0.85))
        .with(Layer::tri(180.0).slide(5.0, 0.0, 0.02, 1.0).perc(0.001, 0.08).amp(0.45))
        .rev(0.22)
}

pub fn snare_heavy() -> Patch {
    Patch::new()
        .with(Layer::tri(170.0).slide(9.0, 0.0, 0.03, 1.5).perc(0.001, 0.13).drive(0.6).amp(0.6))
        .with(Layer::noise(Wave::White).bp(2800.0, 1700.0, 0.2, 0.7).perc(0.0008, 0.25).curve(3).drive(0.5).amp(0.9))
        .rev(0.25)
}

pub fn hat_el() -> Patch {
    Patch::new()
        .with(Layer::new(Wave::Metal, 330.0).hp(7500.0, 7500.0, 0.0, 0.8).perc(0.0005, 0.04).curve(3).amp(0.6))
        .with(Layer::noise(Wave::White).hp(9000.0, 9000.0, 0.0, 0.7).perc(0.0005, 0.025).curve(3).amp(0.3))
}

pub fn ohat() -> Patch {
    Patch::new()
        .with(Layer::new(Wave::Metal, 330.0).hp(6500.0, 6500.0, 0.0, 0.8).env(0.001, 0.3, 0.0, 0.03).curve(3).amp(0.55))
        .with(Layer::noise(Wave::White).hp(8000.0, 8000.0, 0.0, 0.7).env(0.001, 0.22, 0.0, 0.03).curve(3).amp(0.25))
}

pub fn hat_chip() -> Patch {
    Patch::new().with(Layer::new(Wave::LfsrShort, 3000.0).hp(4000.0, 4000.0, 0.0, 0.7).perc(0.0005, 0.035).curve(2).amp(0.5))
}

pub fn shaker() -> Patch {
    Patch::new().with(Layer::noise(Wave::White).bp(6500.0, 6500.0, 0.0, 1.0).env(0.012, 0.06, 0.0, 0.02).curve(2).amp(0.7))
}

pub fn rim() -> Patch {
    Patch::new()
        .with(Layer::sine(1700.0).perc(0.0005, 0.018).amp(0.5))
        .with(Layer::tri(420.0).perc(0.0005, 0.03).amp(0.4))
        .with(Layer::noise(Wave::White).bp(4000.0, 4000.0, 0.0, 1.5).perc(0.0003, 0.01).amp(0.3))
        .rev(0.2)
}

pub fn woodblock() -> Patch {
    Patch::new()
        .with(Layer::sine(880.0).slide(3.0, 0.0, 0.01, 1.0).perc(0.0005, 0.06).curve(3).amp(0.6))
        .with(Layer::sine(2350.0).perc(0.0005, 0.02).curve(3).amp(0.2))
        .rev(0.3)
}

pub fn tom() -> Patch {
    Patch::new()
        .with(Layer::sine(105.0).slide(7.0, 0.0, 0.05, 2.0).env(0.001, 0.38, 0.0, 0.03).curve(2).amp(0.9))
        .with(Layer::noise(Wave::Pink).bp(500.0, 300.0, 0.05, 1.0).perc(0.001, 0.05).amp(0.35))
        .rev(0.25)
}

pub fn timpani() -> Patch {
    Patch::new()
        .with(Layer::sine(88.0).slide(1.5, 0.0, 0.1, 1.0).env(0.002, 1.1, 0.0, 0.1).curve(2).amp(0.9))
        .with(Layer::sine(132.0).env(0.002, 0.6, 0.0, 0.1).curve(2).amp(0.3))
        .with(Layer::noise(Wave::Brown).lp(400.0, 400.0, 0.0, 0.7).perc(0.001, 0.08).amp(0.5))
        .rev(0.4)
}

pub fn crash() -> Patch {
    Patch::new()
        .with(Layer::new(Wave::Metal, 410.0).hp(4200.0, 4200.0, 0.0, 0.7).env(0.001, 1.7, 0.0, 0.05).curve(3).amp(0.5))
        .with(Layer::noise(Wave::White).hp(6000.0, 6000.0, 0.0, 0.7).env(0.001, 1.3, 0.0, 0.05).curve(3).amp(0.35))
        .rev(0.3)
}

pub fn ride() -> Patch {
    Patch::new()
        .with(Layer::new(Wave::Metal, 520.0).hp(5000.0, 5000.0, 0.0, 0.7).env(0.001, 0.5, 0.0, 0.05).curve(3).amp(0.45))
        .with(Layer::sine(3200.0).perc(0.001, 0.25).curve(3).amp(0.08))
}

pub fn heartbeat() -> Patch {
    Patch::new()
        .with(Layer::sine(48.0).slide(5.0, 0.0, 0.03, 1.5).env(0.004, 0.25, 0.0, 0.03).curve(2).amp(1.0))
        .with(Layer::noise(Wave::Brown).lp(200.0, 200.0, 0.0, 0.7).perc(0.002, 0.08).amp(0.4))
}
