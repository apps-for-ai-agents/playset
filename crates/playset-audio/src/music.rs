use crate::dsp::{db, midi_hz, semis, sin_turns, Noise, Svf};
use crate::inst::*;
use crate::rng::{mix, Rng};
use crate::synth::{Patch, Voice};

pub const LEAD: u8 = 0;
pub const COUNTER: u8 = 1;
pub const BASS: u8 = 2;
pub const PAD: u8 = 3;
pub const ARP: u8 = 4;
pub const KICK: u8 = 5;
pub const SNARE: u8 = 6;
pub const HAT: u8 = 7;
pub const OHAT: u8 = 8;
pub const PERC: u8 = 9;
pub const CRASH: u8 = 10;
pub const TOM: u8 = 11;
pub const NT: usize = 12;

pub const TRACK_NAMES: [&str; NT] = ["lead", "counter", "bass", "pad", "arp", "kick", "snare", "hat", "ohat", "perc", "crash", "tom"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Q {
    Maj,
    Min,
    Dim,
    Sus2,
    Sus4,
    Maj7,
    Min7,
    Dom7,
    Add9,
    Min9,
    Pow,
    Dim7,
    Aug,
}

pub fn q_iv(q: Q) -> &'static [i32] {
    match q {
        Q::Maj => &[0, 4, 7],
        Q::Min => &[0, 3, 7],
        Q::Dim => &[0, 3, 6],
        Q::Sus2 => &[0, 2, 7],
        Q::Sus4 => &[0, 5, 7],
        Q::Maj7 => &[0, 4, 7, 11],
        Q::Min7 => &[0, 3, 7, 10],
        Q::Dom7 => &[0, 4, 7, 10],
        Q::Add9 => &[0, 4, 7, 14],
        Q::Min9 => &[0, 3, 7, 10, 14],
        Q::Pow => &[0, 7, 12],
        Q::Dim7 => &[0, 3, 6, 9],
        Q::Aug => &[0, 4, 8],
    }
}

pub type Ch = (i32, Q);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bass {
    Sustain,
    Halves,
    RootFifth,
    Octave8,
    Pulse8,
    Pulse16,
    Syncop,
    Waltz,
    Chip,
    Ostinato,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pad {
    Sustain,
    Stabs(&'static str),
    Off,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ArpKind {
    Up,
    UpDown,
    Alberti,
    Random,
    Down,
}

#[derive(Clone, Copy, Debug)]
pub struct Arp {
    pub rate: f32,
    pub kind: ArpKind,
    pub notes: usize,
    pub center: i32,
    pub gate: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Mel {
    pub cells: &'static [&'static [i8]],
    pub end: u32,
    pub leap: f32,
    pub lo: i32,
    pub hi: i32,
    pub sparse: bool,
    pub gate: f32,
}

pub struct Style {
    pub name: &'static str,
    pub bpm: f32,
    pub bar: u32,
    pub scale: &'static [i32],
    pub keys: &'static [i32],
    pub progs: &'static [&'static [Ch]],
    pub bridges: &'static [&'static [Ch]],
    pub chord_steps: u32,
    pub swing16: f32,
    pub swing8: f32,
    pub human: f32,
    pub kick: &'static [&'static str],
    pub snare: &'static [&'static str],
    pub hat: &'static [&'static str],
    pub ohat: &'static [&'static str],
    pub perc: &'static [&'static str],
    pub fill: &'static str,
    pub toms: &'static str,
    pub crash: bool,
    pub bass: Bass,
    pub bass_lo: i32,
    pub pad: Pad,
    pub pad_center: i32,
    pub arp: Option<Arp>,
    pub mel: Mel,
    pub insts: [fn() -> Patch; NT],
    pub levels: [f32; NT],
    pub thresholds: [f32; NT],
    pub dly_beats: f32,
    pub lofi: bool,
}

const MAJOR: &[i32] = &[0, 2, 4, 5, 7, 9, 11];
const MINOR: &[i32] = &[0, 2, 3, 5, 7, 8, 10];
const HARM: &[i32] = &[0, 2, 3, 5, 7, 8, 11];
const PHRYG_DOM: &[i32] = &[0, 1, 4, 5, 7, 8, 10];

const TH: [f32; NT] = [0.45, 0.9, 0.12, 0.0, 0.65, 0.3, 0.4, 0.5, 0.75, 0.7, 0.6, 0.55];

const BUSY: &[&[i8]] = &[&[4], &[2, 2], &[2, 2], &[3, 1], &[1, 1, 2], &[2, 1, 1], &[-2, 2], &[6, 2], &[2, 4, 2], &[4, 4]];
const MID: &[&[i8]] = &[&[4], &[4], &[2, 2], &[3, 1], &[6, 2], &[8], &[-2, 2], &[2, 2]];
const CHIP: &[&[i8]] = &[&[2, 2], &[1, 1, 2], &[2, 1, 1], &[1, 1, 1, 1], &[4], &[3, 1], &[-2, 1, 1], &[2, 2]];
const SLOW: &[&[i8]] = &[&[8], &[4, 4], &[12, 4], &[-4, 4], &[6, 2], &[4]];
const HEROIC: &[&[i8]] = &[&[4], &[8], &[6, 2], &[3, 1], &[4], &[2, 2]];
const WALTZ: &[&[i8]] = &[&[4], &[8], &[4], &[2, 2], &[-4, 4]];
const LOFI: &[&[i8]] = &[&[3, 1], &[-2, 2], &[4], &[2, 2], &[6, 2], &[-4, 2, 2], &[1, 3]];

pub static STYLES: &[Style] = &[
    Style {
        name: "upbeat",
        bpm: 124.0,
        bar: 16,
        scale: MAJOR,
        keys: &[0, 2, 5, 7, 9],
        progs: &[
            &[(0, Q::Maj), (7, Q::Maj), (9, Q::Min), (5, Q::Maj)],
            &[(9, Q::Min), (5, Q::Maj), (0, Q::Maj), (7, Q::Maj)],
            &[(0, Q::Maj), (9, Q::Min), (5, Q::Maj), (7, Q::Maj)],
            &[(5, Q::Maj), (7, Q::Maj), (4, Q::Min), (9, Q::Min)],
        ],
        bridges: &[&[(5, Q::Maj), (7, Q::Maj), (9, Q::Min), (9, Q::Min)], &[(2, Q::Min), (7, Q::Maj), (0, Q::Maj), (5, Q::Maj)]],
        chord_steps: 16,
        swing16: 0.0,
        swing8: 0.0,
        human: 0.06,
        kick: &["X...X...X...X..."],
        snare: &["....X.......X..."],
        hat: &["o.x.o.x.o.x.o.x.", "o.x.o.x.o.x.ooxo"],
        ohat: &["..x...x...x...x."],
        perc: &["oxoxoxoxoxoxoxox"],
        fill: "....X...X.x.XxXX",
        toms: "",
        crash: true,
        bass: Bass::Octave8,
        bass_lo: 33,
        pad: Pad::Stabs("..x-..x-..x-..x-"),
        pad_center: 64,
        arp: Some(Arp { rate: 1.0, kind: ArpKind::UpDown, notes: 6, center: 72, gate: 0.7 }),
        mel: Mel { cells: BUSY, end: 6, leap: 0.18, lo: 67, hi: 84, sparse: false, gate: 0.85 },
        insts: [pulse_lead, bell, saw_bass, stab, pluck, kick_el, clap, hat_el, ohat, shaker, crash, tom],
        levels: [-9.0, -17.0, -8.0, -15.0, -17.0, -5.0, -10.0, -19.0, -21.0, -22.0, -19.0, -12.0],
        thresholds: TH,
        dly_beats: 0.75,
        lofi: false,
    },
    Style {
        name: "chiptune",
        bpm: 150.0,
        bar: 16,
        scale: MAJOR,
        keys: &[0, 2, 4, 7, 9],
        progs: &[
            &[(0, Q::Maj), (5, Q::Maj), (7, Q::Maj), (0, Q::Maj)],
            &[(0, Q::Maj), (9, Q::Min), (5, Q::Maj), (7, Q::Maj)],
            &[(9, Q::Min), (5, Q::Maj), (7, Q::Maj), (0, Q::Maj)],
            &[(0, Q::Maj), (7, Q::Maj), (5, Q::Maj), (7, Q::Maj)],
        ],
        bridges: &[&[(5, Q::Maj), (7, Q::Maj), (4, Q::Min), (9, Q::Min)], &[(2, Q::Min), (7, Q::Maj), (5, Q::Maj), (7, Q::Maj)]],
        chord_steps: 16,
        swing16: 0.0,
        swing8: 0.0,
        human: 0.0,
        kick: &["X.....X...X.....", "X.....X...X...X."],
        snare: &["....X.......X..."],
        hat: &["x.x.x.x.x.x.x.x.", "x.x.x.x.x.x.xxx."],
        ohat: &[],
        perc: &[],
        fill: "....X...X.X.XXXX",
        toms: "",
        crash: false,
        bass: Bass::Chip,
        bass_lo: 38,
        pad: Pad::Off,
        pad_center: 64,
        arp: Some(Arp { rate: 0.5, kind: ArpKind::Up, notes: 3, center: 62, gate: 0.9 }),
        mel: Mel { cells: CHIP, end: 4, leap: 0.2, lo: 69, hi: 88, sparse: false, gate: 0.8 },
        insts: [chip_lead, chip_counter, chip_tri, none, chip_harm, kick_chip, snare_chip, hat_chip, none, none, none, none],
        levels: [-9.0, -16.0, -7.0, -60.0, -16.0, -7.0, -11.0, -19.0, -60.0, -60.0, -60.0, -60.0],
        thresholds: [0.45, 0.9, 0.0, 0.0, 0.2, 0.3, 0.4, 0.55, 1.1, 1.1, 1.1, 1.1],
        dly_beats: 0.75,
        lofi: false,
    },
    Style {
        name: "cozy",
        bpm: 96.0,
        bar: 16,
        scale: MAJOR,
        keys: &[0, 2, 5, 7, 10],
        progs: &[
            &[(5, Q::Maj7), (7, Q::Dom7), (4, Q::Min7), (9, Q::Min7)],
            &[(0, Q::Maj7), (9, Q::Min7), (2, Q::Min7), (7, Q::Dom7)],
            &[(0, Q::Add9), (4, Q::Min7), (5, Q::Maj7), (5, Q::Maj7)],
            &[(0, Q::Maj7), (5, Q::Maj7), (4, Q::Min7), (9, Q::Min7)],
        ],
        bridges: &[&[(2, Q::Min7), (7, Q::Dom7), (0, Q::Maj7), (9, Q::Min7)], &[(5, Q::Maj7), (4, Q::Min7), (2, Q::Min7), (7, Q::Sus4)]],
        chord_steps: 16,
        swing16: 0.0,
        swing8: 0.55,
        human: 0.08,
        kick: &["X.......X.o.....", "X.......X......."],
        snare: &["....x.......x..."],
        hat: &[],
        ohat: &[],
        perc: &["x.o.x.o.x.o.x.o.", "x.o.x.o.x.o.x.oo"],
        fill: "....x.......x.oo",
        toms: "",
        crash: false,
        bass: Bass::RootFifth,
        bass_lo: 33,
        pad: Pad::Stabs("x-----x---------"),
        pad_center: 62,
        arp: Some(Arp { rate: 2.0, kind: ArpKind::Alberti, notes: 4, center: 72, gate: 0.9 }),
        mel: Mel { cells: MID, end: 8, leap: 0.15, lo: 67, hi: 83, sparse: false, gate: 0.9 },
        insts: [flute, marimba, upright, epiano, marimba, kick_soft, rim, hat_el, ohat, shaker, ride, tom],
        levels: [-9.0, -18.0, -8.0, -12.0, -17.0, -9.0, -15.0, -60.0, -60.0, -20.0, -60.0, -60.0],
        thresholds: [0.45, 0.9, 0.12, 0.0, 0.65, 0.3, 0.4, 1.1, 1.1, 0.5, 1.1, 1.1],
        dly_beats: 0.75,
        lofi: false,
    },
    Style {
        name: "lofi",
        bpm: 80.0,
        bar: 16,
        scale: MAJOR,
        keys: &[0, 2, 3, 5, 8],
        progs: &[
            &[(2, Q::Min7), (7, Q::Dom7), (0, Q::Maj7), (9, Q::Min7)],
            &[(5, Q::Maj7), (4, Q::Min7), (2, Q::Min7), (0, Q::Maj7)],
            &[(0, Q::Maj7), (9, Q::Min7), (2, Q::Min9), (7, Q::Dom7)],
            &[(9, Q::Min9), (2, Q::Min7), (7, Q::Dom7), (0, Q::Maj7)],
        ],
        bridges: &[&[(5, Q::Maj7), (7, Q::Dom7), (4, Q::Min7), (9, Q::Min7)]],
        chord_steps: 16,
        swing16: 0.3,
        swing8: 0.0,
        human: 0.1,
        kick: &["X.........X.....", "X.....o...X....."],
        snare: &["....X.......X..."],
        hat: &["x.o.x.o.x.o.x.o.", "x.o.x.o.x.o.x.ox"],
        ohat: &[],
        perc: &["...........o...."],
        fill: "....X.......X.o.",
        toms: "",
        crash: false,
        bass: Bass::Syncop,
        bass_lo: 31,
        pad: Pad::Sustain,
        pad_center: 60,
        arp: Some(Arp { rate: 2.0, kind: ArpKind::Random, notes: 5, center: 72, gate: 0.8 }),
        mel: Mel { cells: LOFI, end: 6, leap: 0.12, lo: 64, hi: 79, sparse: true, gate: 0.9 },
        insts: [mellow_lead, bell, round_bass, epiano, pluck, kick_boom, snare_lofi, hat_el, ohat, rim, crash, tom],
        levels: [-11.0, -20.0, -7.0, -11.0, -19.0, -6.0, -11.0, -21.0, -60.0, -19.0, -60.0, -60.0],
        thresholds: [0.5, 0.92, 0.12, 0.0, 0.75, 0.25, 0.35, 0.45, 1.1, 0.7, 1.1, 1.1],
        dly_beats: 0.75,
        lofi: true,
    },
    Style {
        name: "racing",
        bpm: 150.0,
        bar: 16,
        scale: MINOR,
        keys: &[2, 4, 7, 9, 11],
        progs: &[
            &[(0, Q::Min), (8, Q::Maj), (10, Q::Maj), (0, Q::Min)],
            &[(0, Q::Min), (10, Q::Maj), (8, Q::Maj), (10, Q::Maj)],
            &[(0, Q::Min), (5, Q::Min), (8, Q::Maj), (7, Q::Maj)],
            &[(0, Q::Min), (3, Q::Maj), (10, Q::Maj), (8, Q::Maj)],
        ],
        bridges: &[&[(8, Q::Maj), (10, Q::Maj), (0, Q::Min), (0, Q::Min)], &[(5, Q::Min), (7, Q::Min), (8, Q::Maj), (10, Q::Maj)]],
        chord_steps: 16,
        swing16: 0.0,
        swing8: 0.0,
        human: 0.04,
        kick: &["X...X...X...X...", "X...X...X...X.x."],
        snare: &["....X.......X..."],
        hat: &["xoxoxoxoxoxoxoxo"],
        ohat: &["..x...x...x...x."],
        perc: &[],
        fill: "....X...XxXxXXXX",
        toms: "",
        crash: true,
        bass: Bass::Pulse8,
        bass_lo: 33,
        pad: Pad::Sustain,
        pad_center: 62,
        arp: Some(Arp { rate: 1.0, kind: ArpKind::Up, notes: 4, center: 72, gate: 0.6 }),
        mel: Mel { cells: BUSY, end: 6, leap: 0.2, lo: 64, hi: 83, sparse: false, gate: 0.85 },
        insts: [saw_lead, bell, saw_bass, supersaw_pad, pluck, kick_el, snare_el, hat_el, ohat, shaker, crash, tom],
        levels: [-9.0, -18.0, -7.0, -16.0, -17.0, -5.0, -9.0, -20.0, -21.0, -60.0, -18.0, -12.0],
        thresholds: TH,
        dly_beats: 0.75,
        lofi: false,
    },
    Style {
        name: "tense",
        bpm: 96.0,
        bar: 16,
        scale: HARM,
        keys: &[2, 4, 5, 7, 9],
        progs: &[
            &[(0, Q::Min), (1, Q::Maj), (0, Q::Min), (1, Q::Maj)],
            &[(0, Q::Min), (5, Q::Min), (0, Q::Min), (7, Q::Maj)],
            &[(0, Q::Min), (8, Q::Maj), (5, Q::Min), (7, Q::Maj)],
        ],
        bridges: &[&[(5, Q::Min), (5, Q::Min), (7, Q::Maj), (7, Q::Dom7)], &[(8, Q::Maj), (1, Q::Maj), (7, Q::Maj), (7, Q::Maj)]],
        chord_steps: 16,
        swing16: 0.0,
        swing8: 0.0,
        human: 0.03,
        kick: &["X..x............", "X..x........X..."],
        snare: &["............o...", "............o.o."],
        hat: &["x...x...x...x...", "x...x...x...x.x."],
        ohat: &[],
        perc: &["..x...x...x...x."],
        fill: "........o.o.oxoX",
        toms: "X.......x.......",
        crash: false,
        bass: Bass::Ostinato,
        bass_lo: 33,
        pad: Pad::Sustain,
        pad_center: 58,
        arp: Some(Arp { rate: 1.0, kind: ArpKind::UpDown, notes: 4, center: 60, gate: 0.5 }),
        mel: Mel { cells: SLOW, end: 8, leap: 0.25, lo: 67, hi: 82, sparse: true, gate: 0.9 },
        insts: [pizz, bell, dark_bass, dark_pad, pizz, heartbeat, rim, hat_el, ohat, woodblock, crash, timpani],
        levels: [-11.0, -20.0, -8.0, -12.0, -17.0, -6.0, -17.0, -22.0, -60.0, -22.0, -60.0, -12.0],
        thresholds: [0.6, 0.92, 0.12, 0.0, 0.45, 0.2, 0.75, 0.55, 1.1, 0.7, 1.1, 0.8],
        dly_beats: 0.5,
        lofi: false,
    },
    Style {
        name: "epic",
        bpm: 100.0,
        bar: 16,
        scale: MINOR,
        keys: &[0, 2, 4, 7, 9],
        progs: &[
            &[(0, Q::Min), (8, Q::Maj), (3, Q::Maj), (10, Q::Maj)],
            &[(0, Q::Min), (8, Q::Maj), (10, Q::Maj), (0, Q::Min)],
            &[(0, Q::Min), (5, Q::Min), (8, Q::Maj), (10, Q::Maj)],
        ],
        bridges: &[&[(8, Q::Maj), (10, Q::Maj), (3, Q::Maj), (7, Q::Maj)], &[(5, Q::Min), (8, Q::Maj), (10, Q::Sus4), (10, Q::Maj)]],
        chord_steps: 16,
        swing16: 0.0,
        swing8: 0.0,
        human: 0.04,
        kick: &["X.......X.x.....", "X.......X.x...x."],
        snare: &["........X.......", "........X.....o."],
        hat: &[],
        ohat: &[],
        perc: &["x.x.x.x.x.x.x.x."],
        fill: "X.x.X.x.XxXxXXXX",
        toms: "....x.......x.x.",
        crash: true,
        bass: Bass::Halves,
        bass_lo: 31,
        pad: Pad::Sustain,
        pad_center: 60,
        arp: Some(Arp { rate: 2.0, kind: ArpKind::Up, notes: 4, center: 60, gate: 0.6 }),
        mel: Mel { cells: HEROIC, end: 8, leap: 0.3, lo: 62, hi: 81, sparse: false, gate: 0.95 },
        insts: [brass, choir, strings, strings, spiccato, taiko, snare_heavy, hat_el, ohat, shaker, crash, tom],
        levels: [-9.0, -15.0, -9.0, -13.0, -15.0, -5.0, -11.0, -60.0, -60.0, -24.0, -17.0, -11.0],
        thresholds: [0.45, 0.85, 0.1, 0.0, 0.3, 0.35, 0.5, 1.1, 1.1, 0.8, 0.6, 0.6],
        dly_beats: 0.5,
        lofi: false,
    },
    Style {
        name: "spooky",
        bpm: 108.0,
        bar: 12,
        scale: HARM,
        keys: &[2, 4, 7, 9, 11],
        progs: &[
            &[(0, Q::Min), (5, Q::Min), (0, Q::Min), (7, Q::Maj)],
            &[(0, Q::Min), (8, Q::Maj), (5, Q::Min), (7, Q::Dom7)],
            &[(0, Q::Min), (2, Q::Dim), (5, Q::Min), (7, Q::Maj)],
        ],
        bridges: &[&[(8, Q::Maj), (5, Q::Min), (11, Q::Dim7), (7, Q::Maj)], &[(5, Q::Min), (0, Q::Min), (8, Q::Maj), (7, Q::Dom7)]],
        chord_steps: 12,
        swing16: 0.0,
        swing8: 0.0,
        human: 0.05,
        kick: &["X...........", "X.......x..."],
        snare: &[],
        hat: &["x...x...x...", "x...x...x.x."],
        ohat: &[],
        perc: &["....x...x...", "....x...x.x."],
        fill: "",
        toms: "",
        crash: false,
        bass: Bass::Waltz,
        bass_lo: 33,
        pad: Pad::Stabs("....x-..x-.."),
        pad_center: 60,
        arp: Some(Arp { rate: 2.0, kind: ArpKind::UpDown, notes: 5, center: 79, gate: 0.8 }),
        mel: Mel { cells: WALTZ, end: 8, leap: 0.2, lo: 67, hi: 84, sparse: false, gate: 0.95 },
        insts: [theremin, celesta, pizz, organ, celesta, heartbeat, rim, rim, ohat, woodblock, crash, timpani],
        levels: [-10.0, -19.0, -9.0, -15.0, -17.0, -7.0, -60.0, -24.0, -60.0, -20.0, -60.0, -60.0],
        thresholds: [0.5, 0.9, 0.1, 0.0, 0.35, 0.25, 1.1, 0.7, 1.1, 0.6, 1.1, 1.1],
        dly_beats: 1.0,
        lofi: false,
    },
    Style {
        name: "boss",
        bpm: 168.0,
        bar: 16,
        scale: PHRYG_DOM,
        keys: &[2, 4, 5, 7, 9],
        progs: &[
            &[(0, Q::Maj), (1, Q::Maj), (0, Q::Maj), (10, Q::Min)],
            &[(0, Q::Maj), (8, Q::Maj), (1, Q::Maj), (0, Q::Maj)],
            &[(0, Q::Pow), (1, Q::Pow), (5, Q::Min), (0, Q::Pow)],
        ],
        bridges: &[&[(5, Q::Min), (1, Q::Maj), (10, Q::Min), (0, Q::Maj)], &[(8, Q::Maj), (10, Q::Min), (1, Q::Maj), (1, Q::Maj)]],
        chord_steps: 16,
        swing16: 0.0,
        swing8: 0.0,
        human: 0.03,
        kick: &["X.x.X.x.X.x.X.x.", "X.xxX.x.X.xxX.x."],
        snare: &["....X.......X..."],
        hat: &["xoxoxoxoxoxoxoxo"],
        ohat: &[],
        perc: &[],
        fill: "....X.X.XXXXXXXX",
        toms: "........X.X.x.x.",
        crash: true,
        bass: Bass::Pulse16,
        bass_lo: 33,
        pad: Pad::Sustain,
        pad_center: 58,
        arp: Some(Arp { rate: 1.0, kind: ArpKind::UpDown, notes: 6, center: 70, gate: 0.6 }),
        mel: Mel { cells: BUSY, end: 4, leap: 0.22, lo: 62, hi: 82, sparse: false, gate: 0.85 },
        insts: [dist_lead, brass, dist_bass, dark_pad, pluck, kick_heavy, snare_heavy, hat_el, ohat, shaker, crash, tom],
        levels: [-10.0, -16.0, -8.0, -15.0, -18.0, -6.0, -9.0, -20.0, -60.0, -60.0, -16.0, -11.0],
        thresholds: [0.45, 0.85, 0.1, 0.0, 0.6, 0.25, 0.35, 0.5, 1.1, 1.1, 0.55, 0.7],
        dly_beats: 0.75,
        lofi: false,
    },
    Style {
        name: "calm",
        bpm: 72.0,
        bar: 16,
        scale: MAJOR,
        keys: &[0, 2, 5, 7, 9],
        progs: &[
            &[(0, Q::Maj7), (5, Q::Maj7)],
            &[(0, Q::Add9), (9, Q::Min7), (5, Q::Maj7), (7, Q::Sus4)],
            &[(5, Q::Maj7), (0, Q::Add9)],
        ],
        bridges: &[&[(9, Q::Min7), (5, Q::Maj7)], &[(4, Q::Min7), (5, Q::Maj7)]],
        chord_steps: 32,
        swing16: 0.0,
        swing8: 0.0,
        human: 0.08,
        kick: &["X..............."],
        snare: &[],
        hat: &[],
        ohat: &[],
        perc: &["....o.......o...", "....o.......o.o."],
        fill: "",
        toms: "",
        crash: false,
        bass: Bass::Sustain,
        bass_lo: 33,
        pad: Pad::Sustain,
        pad_center: 62,
        arp: Some(Arp { rate: 2.0, kind: ArpKind::UpDown, notes: 6, center: 67, gate: 1.4 }),
        mel: Mel { cells: SLOW, end: 12, leap: 0.2, lo: 72, hi: 88, sparse: true, gate: 1.0 },
        insts: [bell, harp, sub_bass, warm_pad, harp, kick_soft, rim, hat_el, ohat, shaker, crash, tom],
        levels: [-12.0, -20.0, -11.0, -10.0, -17.0, -16.0, -60.0, -60.0, -60.0, -24.0, -60.0, -60.0],
        thresholds: [0.45, 0.92, 0.15, 0.0, 0.3, 0.85, 1.1, 1.1, 1.1, 0.7, 1.1, 1.1],
        dly_beats: 0.75,
        lofi: false,
    },
];

pub static STINGERS: &[&str] = &["win", "lose"];

pub static STYLE_ALIASES: &[(&str, &str)] = &[
    ("happy", "upbeat"),
    ("pop", "upbeat"),
    ("chip", "chiptune"),
    ("8bit", "chiptune"),
    ("retro", "chiptune"),
    ("arcade", "chiptune"),
    ("lo-fi", "lofi"),
    ("chill", "lofi"),
    ("race", "racing"),
    ("action", "racing"),
    ("suspense", "tense"),
    ("stealth", "tense"),
    ("heroic", "epic"),
    ("battle", "epic"),
    ("orchestral", "epic"),
    ("horror", "spooky"),
    ("halloween", "spooky"),
    ("creepy", "spooky"),
    ("fight", "boss"),
    ("ambient", "calm"),
    ("peaceful", "calm"),
    ("relax", "calm"),
    ("farm", "cozy"),
    ("village", "cozy"),
    ("victory", "win"),
    ("gameover", "lose"),
    ("game_over", "lose"),
];

pub fn style_index(name: &str) -> Option<usize> {
    let n = name.trim();
    let n = STYLE_ALIASES.iter().find(|(a, _)| a.eq_ignore_ascii_case(n)).map(|(_, b)| *b).unwrap_or(n);
    if let Some(i) = STYLES.iter().position(|s| s.name.eq_ignore_ascii_case(n)) {
        return Some(i);
    }
    STINGERS.iter().position(|s| s.eq_ignore_ascii_case(n)).map(|i| STYLES.len() + i)
}

pub fn style_name(idx: usize) -> &'static str {
    if idx < STYLES.len() {
        STYLES[idx].name
    } else {
        STINGERS[idx - STYLES.len()]
    }
}

pub fn parse_key(s: &str) -> Option<i32> {
    let s = s.trim();
    let mut c = s.chars();
    let base: i32 = match c.next()?.to_ascii_uppercase() {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let acc = match c.next() {
        Some('#') | Some('s') => 1,
        Some('b') => -1,
        _ => 0,
    };
    Some((base + acc as i32).rem_euclid(12))
}

#[derive(Clone, Copy, Debug)]
pub struct Note {
    pub at: f64,
    pub len: f32,
    pub midi: f32,
    pub vel: f32,
    pub track: u8,
}

pub struct Song {
    pub notes: Vec<Note>,
    pub len_steps: f64,
    pub looping: bool,
    pub bpm: f32,
    pub key: i32,
    pub bar: u32,
}

#[derive(Clone)]
struct Motif {
    rhythm: Vec<(u32, u32)>,
    moves: Vec<i32>,
}

#[derive(Clone, Copy, PartialEq)]
enum End {
    Free,
    Open,
    Close,
}

struct Comp<'a> {
    st: &'a Style,
    key: i32,
    rng: Rng,
    notes: Vec<Note>,
    chords: Vec<(u32, u32, Ch)>,
    total: u32,
}

impl<'a> Comp<'a> {
    fn chord_at(&self, step: u32) -> (usize, Ch) {
        for (i, c) in self.chords.iter().enumerate() {
            if step >= c.0 && step < c.0 + c.1 {
                return (i, c.2);
            }
        }
        (0, self.chords[0].2)
    }

    fn time(&mut self, step: f32, jitter: bool) -> f64 {
        let mut t = step;
        let si = step.round() as i64;
        if (step - si as f32).abs() < 1e-3 {
            if si % 2 == 1 {
                t += self.st.swing16;
            }
            if si % 4 == 2 {
                t += self.st.swing8;
            }
        }
        if jitter {
            t += self.rng.bi() * self.st.human;
        }
        (t as f64).rem_euclid(self.total as f64)
    }

    fn push(&mut self, step: f32, len: f32, midi: f32, vel: f32, track: u8, jitter: bool) {
        if self.st.levels[track as usize] <= -59.0 {
            return;
        }
        let at = self.time(step, jitter);
        let v = (vel * (1.0 + 0.08 * self.rng.bi())).clamp(0.05, 1.2);
        self.notes.push(Note { at, len, midi, vel: v, track });
    }

    fn chord_pcs(&self, ch: Ch) -> [bool; 12] {
        let mut m = [false; 12];
        for &i in q_iv(ch.1) {
            m[((self.key + ch.0 + i).rem_euclid(12)) as usize] = true;
        }
        m
    }

    fn allowed(&self, ch: Ch, lo: i32, hi: i32) -> (Vec<i32>, Vec<i32>) {
        let ct = self.chord_pcs(ch);
        let mut sc = [false; 12];
        for &s in self.st.scale {
            sc[((self.key + s).rem_euclid(12)) as usize] = true;
        }
        let mut set = Vec::new();
        let mut tones = Vec::new();
        for m in lo..=hi {
            let pc = m.rem_euclid(12) as usize;
            let below = (pc + 11) % 12;
            let is_ct = ct[pc];
            if is_ct {
                tones.push(m);
                set.push(m);
            } else if sc[pc] && !ct[below] {
                set.push(m);
            }
        }
        if tones.is_empty() {
            tones.push((lo + hi) / 2);
        }
        if set.is_empty() {
            set = tones.clone();
        }
        (set, tones)
    }

    fn gen_rhythm(&mut self, cells: &[&[i8]], end: u32) -> Vec<(u32, u32)> {
        let bar = self.st.bar;
        let total = bar * 2;
        let end = end.min(bar);
        let body = total - end;
        let mut out = Vec::new();
        let mut pos = 0u32;
        while pos < body {
            let left = body - pos;
            let mut chosen: Option<&[i8]> = None;
            for _ in 0..24 {
                let c = *self.rng.pick(cells);
                let s: i32 = c.iter().map(|&v| (v as i32).abs()).sum();
                if s as u32 <= left {
                    chosen = Some(c);
                    break;
                }
            }
            match chosen {
                Some(c) => {
                    for &v in c {
                        if v > 0 {
                            out.push((pos, v as u32));
                            pos += v as u32;
                        } else {
                            pos += (-v) as u32;
                        }
                    }
                }
                None => {
                    out.push((pos, left));
                    pos += left;
                }
            }
        }
        let breath = if end >= 8 { 2 } else { 0 };
        out.push((body, end - breath));
        if out.len() > 1 && out[0].0 != 0 && self.rng.chance(0.5) {
            out.insert(0, (0, out[0].0));
        }
        out
    }

    fn gen_moves(&mut self, n: usize, leap: f32, bias: f32) -> Vec<i32> {
        let mut v = vec![0];
        let mut last = 0i32;
        for k in 1..n {
            let arch = if k < n / 2 { bias } else { -bias };
            let sign = if self.rng.f32() < 0.5 + arch { 1 } else { -1 };
            let m = if last.abs() >= 3 {
                -last.signum() * (1 + self.rng.below(2) as i32)
            } else if self.rng.chance(leap) {
                sign * (3 + self.rng.below(2) as i32)
            } else if self.rng.chance(0.14) {
                0
            } else {
                sign * (1 + self.rng.chance(0.3) as i32)
            };
            v.push(m);
            last = m;
        }
        v
    }

    fn motif(&mut self, cells: &[&[i8]], bias: f32) -> Motif {
        let r = self.gen_rhythm(cells, self.st.mel.end);
        let m = self.gen_moves(r.len(), self.st.mel.leap, bias);
        Motif { rhythm: r, moves: m }
    }

    fn vary_end(&mut self, m: &Motif) -> Motif {
        let mut v = m.clone();
        let n = v.moves.len();
        for k in n.saturating_sub(2)..n {
            if k > 0 {
                let s = if self.rng.chance(0.5) { 1 } else { -1 };
                v.moves[k] = s * (1 + self.rng.below(3) as i32);
            }
        }
        v
    }

    fn realize(&mut self, m: &Motif, start: u32, anchor: i32, end: End, track: u8, vel: f32) -> i32 {
        let mel = self.st.mel;
        let bar = self.st.bar;
        let strong_every = if bar == 12 { 12 } else { 8 };
        let mut cur = anchor;
        let n = m.rhythm.len();
        let tonic_pc = self.key.rem_euclid(12);
        for k in 0..n {
            let (pos, len) = m.rhythm[k];
            let t = start + pos;
            let (_, ch) = self.chord_at(t);
            let (set, tones) = self.allowed(ch, mel.lo, mel.hi);
            let strong = pos % strong_every == 0;
            let mut p = if k == 0 {
                nearest(&tones, anchor)
            } else {
                let i = nearest_idx(&set, cur) as i32 + m.moves[k];
                let last = set.len() as i32 - 1;
                let j = if i < 0 {
                    (-i).min(last)
                } else if i > last {
                    (2 * last - i).max(0)
                } else {
                    i
                };
                let c = set[j as usize];
                if strong {
                    nearest_dir(&tones, c, m.moves[k].signum())
                } else {
                    c
                }
            };
            if k == n - 1 {
                match end {
                    End::Free => {}
                    End::Open => {
                        let root_pc = (self.key + ch.0).rem_euclid(12);
                        let cand: Vec<i32> = tones.iter().copied().filter(|&x| x.rem_euclid(12) != root_pc).collect();
                        if !cand.is_empty() {
                            p = nearest(&cand, p);
                        }
                    }
                    End::Close => {
                        let cand: Vec<i32> = tones.iter().copied().filter(|&x| x.rem_euclid(12) == tonic_pc).collect();
                        let cand = if cand.is_empty() {
                            let root_pc = (self.key + ch.0).rem_euclid(12);
                            tones.iter().copied().filter(|&x| x.rem_euclid(12) == root_pc).collect()
                        } else {
                            cand
                        };
                        if !cand.is_empty() {
                            p = nearest(&cand, p);
                        }
                    }
                }
            }
            let accent = if pos % bar == 0 {
                1.0
            } else if strong {
                0.92
            } else {
                0.8
            };
            let gl = (len as f32 * mel.gate).max(0.5);
            self.push(t as f32, gl, p as f32, vel * accent, track, true);
            if self.st.levels[COUNTER as usize] > -59.0 && p + 12 <= 98 {
                self.push(t as f32, gl, (p + 12) as f32, vel * accent * 0.7, COUNTER, true);
            }
            cur = p;
        }
        cur
    }

    fn melody(&mut self) {
        let mel = self.st.mel;
        let bar = self.st.bar;
        let center = (mel.lo + mel.hi) / 2;
        let a = self.motif(mel.cells, 0.15);
        let b = self.motif(mel.cells, 0.25);
        let c = self.motif(mel.cells, 0.1);
        let a1 = self.vary_end(&a);
        let c1 = self.vary_end(&c);
        let ph = bar * 2;
        let plan: Vec<(Option<Motif>, i32, End)> = if mel.sparse {
            vec![
                (Some(a.clone()), center, End::Open),
                (None, 0, End::Free),
                (Some(a1), center, End::Open),
                (None, 0, End::Free),
                (Some(c), center + 3, End::Open),
                (None, 0, End::Free),
                (Some(a), center, End::Close),
                (None, 0, End::Free),
            ]
        } else {
            vec![
                (Some(a.clone()), center, End::Free),
                (Some(a1.clone()), center, End::Open),
                (Some(b), center + 4, End::Free),
                (Some(a.clone()), center, End::Close),
                (Some(c), center + 2, End::Free),
                (Some(c1), center + 2, End::Open),
                (Some(a1), center, End::Free),
                (Some(a), center, End::Close),
            ]
        };
        for (i, (m, an, e)) in plan.iter().enumerate() {
            if let Some(m) = m {
                self.realize(m, i as u32 * ph, *an, *e, LEAD, 0.9);
            }
        }
    }

    fn bass_note(&self, pc_off: i32) -> i32 {
        let lo = self.st.bass_lo;
        let pc = (self.key + pc_off).rem_euclid(12);
        lo + (pc - lo).rem_euclid(12)
    }

    fn bass(&mut self) {
        let bar = self.st.bar;
        let n = self.chords.len();
        for ci in 0..n {
            let (s, len, ch) = self.chords[ci];
            let next = self.chords[(ci + 1) % n].2;
            let root = self.bass_note(ch.0);
            let fifth = root + 7;
            let next_root = self.bass_note(next.0);
            let approach = if next_root > root { next_root - 1 } else { next_root + 1 };
            let mut b0 = s;
            while b0 < s + len {
                let last_bar = b0 + bar >= s + len;
                match self.st.bass {
                    Bass::Sustain => {
                        self.push(b0 as f32, bar as f32 * 0.97, root as f32, 0.9, BASS, false);
                    }
                    Bass::Halves => {
                        self.push(b0 as f32, 7.6, root as f32, 0.95, BASS, false);
                        let second = if last_bar && self.rng.chance(0.5) { root + 12 } else { root };
                        self.push((b0 + 8) as f32, 7.6, second as f32, 0.85, BASS, false);
                    }
                    Bass::RootFifth => {
                        self.push(b0 as f32, 5.5, root as f32, 0.95, BASS, true);
                        self.push((b0 + 8) as f32, 3.6, fifth as f32, 0.8, BASS, true);
                        if last_bar {
                            self.push((b0 + 12) as f32, 1.8, (root + 12) as f32, 0.65, BASS, true);
                            self.push((b0 + 14) as f32, 1.8, approach as f32, 0.7, BASS, true);
                        } else {
                            self.push((b0 + 12) as f32, 3.6, root as f32, 0.7, BASS, true);
                        }
                    }
                    Bass::Octave8 => {
                        for k in 0..8u32 {
                            let p = if k % 2 == 0 { root } else { root + 12 };
                            let p = if last_bar && k == 7 { approach } else { p };
                            self.push((b0 + k * 2) as f32, 1.1, p as f32, if k % 2 == 0 { 0.95 } else { 0.75 }, BASS, false);
                        }
                    }
                    Bass::Pulse8 => {
                        for k in 0..8u32 {
                            let p = if last_bar && k == 7 { fifth } else { root };
                            self.push((b0 + k * 2) as f32, 1.4, p as f32, if k % 2 == 0 { 0.95 } else { 0.7 }, BASS, false);
                        }
                    }
                    Bass::Pulse16 => {
                        for k in 0..16u32 {
                            let p = if k == 14 && last_bar { root + 1 } else if k == 6 || k == 10 { root + 12 } else { root };
                            let v = if k % 4 == 0 { 1.0 } else if k % 2 == 0 { 0.75 } else { 0.6 };
                            self.push((b0 + k) as f32, 0.7, p as f32, v, BASS, false);
                        }
                    }
                    Bass::Syncop => {
                        self.push(b0 as f32, 5.0, root as f32, 0.95, BASS, true);
                        self.push((b0 + 6) as f32, 1.5, root as f32, 0.7, BASS, true);
                        self.push((b0 + 10) as f32, 2.5, fifth as f32, 0.8, BASS, true);
                        if last_bar {
                            self.push((b0 + 14) as f32, 1.6, approach as f32, 0.75, BASS, true);
                        }
                    }
                    Bass::Waltz => {
                        self.push(b0 as f32, 3.5, root as f32, 0.95, BASS, true);
                        if last_bar {
                            self.push((b0 + 8) as f32, 3.0, fifth as f32, 0.6, BASS, true);
                        }
                    }
                    Bass::Chip => {
                        for k in 0..8u32 {
                            let p = if k % 2 == 0 { root } else { root + 12 };
                            let p = if last_bar && k >= 6 { if k == 6 { fifth } else { approach } } else { p };
                            self.push((b0 + k * 2) as f32, 1.0, p as f32, 0.9, BASS, false);
                        }
                    }
                    Bass::Ostinato => {
                        for k in 0..8u32 {
                            let p = if k == 7 && last_bar { root + 1 } else if k == 3 { root + 12 } else { root };
                            let v = if k == 0 { 1.0 } else { 0.72 };
                            self.push((b0 + k * 2) as f32, 1.2, p as f32, v, BASS, false);
                        }
                    }
                }
                b0 += bar;
            }
        }
    }

    fn voicing(&self, ch: Ch, prev: &[i32]) -> Vec<i32> {
        let center = self.st.pad_center;
        let iv = q_iv(ch.1);
        let root_pc = (self.key + ch.0).rem_euclid(12);
        let pcs: Vec<i32> = iv.iter().take(4).map(|&i| (root_pc + i).rem_euclid(12)).collect();
        let mut best: Vec<i32> = Vec::new();
        let mut best_cost = i32::MAX;
        for inv in 0..pcs.len() {
            for base in [center - 12, center - 7, center - 5, center, center + 5] {
                let mut v = Vec::new();
                let mut last = base - 1;
                for k in 0..pcs.len() {
                    let pc = pcs[(inv + k) % pcs.len()];
                    let mut m = last + 1 + (pc - (last + 1)).rem_euclid(12);
                    if m <= last {
                        m += 12;
                    }
                    v.push(m);
                    last = m;
                }
                let span_ok = v.last().unwrap() - v[0] <= 14;
                let mid = (v[0] + v.last().unwrap()) / 2;
                let mut cost = (mid - center).abs() * 2;
                if !span_ok {
                    cost += 50;
                }
                if prev.len() == v.len() {
                    cost += v.iter().zip(prev.iter()).map(|(a, b)| (a - b).abs()).sum::<i32>();
                }
                if cost < best_cost {
                    best_cost = cost;
                    best = v;
                }
            }
        }
        best
    }

    fn pad(&mut self) {
        let mut prev: Vec<i32> = Vec::new();
        let bar = self.st.bar;
        let chords = self.chords.clone();
        for (s, len, ch) in chords {
            let v = self.voicing(ch, &prev);
            match self.st.pad {
                Pad::Off => {}
                Pad::Sustain => {
                    for &m in &v {
                        self.push(s as f32, len as f32 * 0.96, m as f32, 0.8, PAD, false);
                    }
                }
                Pad::Stabs(pat) => {
                    let pb: Vec<u8> = pat.bytes().collect();
                    let mut b0 = s;
                    while b0 < s + len {
                        let mut i = 0;
                        while i < pb.len() {
                            if pb[i] == b'x' {
                                let mut l = 1;
                                while i + l < pb.len() && pb[i + l] == b'-' {
                                    l += 1;
                                }
                                for &m in &v {
                                    self.push((b0 + i as u32) as f32, l as f32 * 0.85, m as f32, 0.8, PAD, true);
                                }
                                i += l;
                            } else {
                                i += 1;
                            }
                        }
                        b0 += bar;
                    }
                }
            }
            prev = v;
        }
    }

    fn arp(&mut self) {
        let a = match self.st.arp {
            Some(a) => a,
            None => return,
        };
        let chords = self.chords.clone();
        for (s, len, ch) in chords {
            let iv = q_iv(ch.1);
            let root_pc = (self.key + ch.0).rem_euclid(12);
            let mut base = a.center - 5 + (root_pc - (a.center - 5)).rem_euclid(12);
            if base > a.center + 2 {
                base -= 12;
            }
            let mut tones: Vec<i32> = Vec::new();
            let mut o = 0;
            while tones.len() < a.notes {
                for &i in iv.iter().take(4) {
                    if i < 12 && tones.len() < a.notes {
                        tones.push(base + i + o);
                    }
                }
                o += 12;
            }
            tones.sort();
            let n = tones.len();
            let count = (len as f32 / a.rate).round() as usize;
            for k in 0..count {
                let t = s as f32 + k as f32 * a.rate;
                let i = match a.kind {
                    ArpKind::Up => k % n,
                    ArpKind::Down => n - 1 - k % n,
                    ArpKind::UpDown => {
                        let p = (2 * n - 2).max(1);
                        let x = k % p;
                        if x < n {
                            x
                        } else {
                            p - x
                        }
                    }
                    ArpKind::Alberti => [0, 2.min(n - 1), 1.min(n - 1), 2.min(n - 1)][k % 4],
                    ArpKind::Random => self.rng.below(n),
                };
                let v = if (t as u32) % 4 == 0 && t.fract() == 0.0 { 0.9 } else { 0.7 };
                self.push(t, a.rate * a.gate, tones[i] as f32, v, ARP, a.rate >= 2.0);
            }
        }
    }

    fn drums(&mut self) {
        let bar = self.st.bar;
        let bars = self.total / bar;
        for b in 0..bars {
            let b0 = b * bar;
            let fill = b % 8 == 7;
            let var = (b % 2) as usize;
            let tracks: [(u8, &[&str]); 5] = [(KICK, self.st.kick), (SNARE, self.st.snare), (HAT, self.st.hat), (OHAT, self.st.ohat), (PERC, self.st.perc)];
            for (tr, pats) in tracks {
                if pats.is_empty() {
                    continue;
                }
                let mut pat = pats[var % pats.len()];
                if fill && tr == SNARE && !self.st.fill.is_empty() {
                    pat = self.st.fill;
                }
                for (i, c) in pat.bytes().enumerate() {
                    let v = match c {
                        b'X' => 1.0,
                        b'x' => 0.75,
                        b'o' => 0.45,
                        _ => 0.0,
                    };
                    if v > 0.0 {
                        let down = i == 0 && tr == KICK;
                        self.push((b0 + i as u32) as f32, 1.0, 0.0, v, tr, !down);
                    }
                }
            }
            if !self.st.toms.is_empty() {
                let pat = if fill { "X.x.X.x.XxXxXXXX" } else { self.st.toms };
                let pat = if pat.len() as u32 != bar { self.st.toms } else { pat };
                for (i, c) in pat.bytes().enumerate() {
                    let v = match c {
                        b'X' => 1.0,
                        b'x' => 0.75,
                        b'o' => 0.45,
                        _ => 0.0,
                    };
                    if v > 0.0 {
                        let pitch = if fill { 5.0 - (i as f32 / bar as f32) * 10.0 } else { 0.0 };
                        self.push((b0 + i as u32) as f32, 1.0, pitch, v, TOM, true);
                    }
                }
            }
            if self.st.crash && (b == 0 || b == 8) {
                self.push(b0 as f32, 1.0, 0.0, 0.9, CRASH, false);
            }
        }
    }

    fn fill_chords(&mut self, start: u32, len: u32, prog: &[Ch]) {
        let cs = self.st.chord_steps;
        let mut t = start;
        let mut i = 0;
        while t < start + len {
            let l = cs.min(start + len - t);
            self.chords.push((t, l, prog[i % prog.len()]));
            t += l;
            i += 1;
        }
    }
}

fn nearest(v: &[i32], x: i32) -> i32 {
    v[nearest_idx(v, x)]
}

fn nearest_idx(v: &[i32], x: i32) -> usize {
    let mut bi = 0;
    let mut bd = i32::MAX;
    for (i, &m) in v.iter().enumerate() {
        let d = (m - x).abs();
        if d < bd {
            bd = d;
            bi = i;
        }
    }
    bi
}

fn nearest_dir(v: &[i32], x: i32, dir: i32) -> i32 {
    let mut best = nearest(v, x);
    let mut bd = i32::MAX;
    for &m in v {
        let d = (m - x).abs();
        let ok = dir == 0 || (m - x).signum() == dir || m == x;
        if ok && d < bd && d <= 4 {
            bd = d;
            best = m;
        }
    }
    best
}

pub fn compose(style_idx: usize, key: Option<i32>, bpm: f32, seed: u64) -> Song {
    if style_idx >= STYLES.len() {
        return stinger(style_idx - STYLES.len(), key.unwrap_or(0), bpm);
    }
    let st = &STYLES[style_idx];
    let mut rng = Rng::new(mix(seed, style_idx as u64 + 1000));
    let key = key.unwrap_or_else(|| *rng.pick(st.keys));
    let total = st.bar * 16;
    let mut c = Comp { st, key, rng, notes: Vec::new(), chords: Vec::new(), total };
    let pa = *c.rng.pick(st.progs);
    let pb = if st.bridges.is_empty() { pa } else { *c.rng.pick(st.bridges) };
    let half = st.bar * 8;
    c.fill_chords(0, half, pa);
    c.fill_chords(half, half / 2, pb);
    c.fill_chords(half + half / 2, half / 2, pa);
    c.melody();
    c.bass();
    c.pad();
    c.arp();
    c.drums();
    let mut notes = c.notes;
    notes.sort_by(|a, b| a.at.partial_cmp(&b.at).unwrap());
    Song { notes, len_steps: total as f64, looping: true, bpm: if bpm > 0.0 { bpm } else { st.bpm }, key, bar: st.bar }
}

fn stinger(which: usize, key: i32, bpm: f32) -> Song {
    let mut notes = Vec::new();
    let k = 60 + key;
    let mut n = |at: f64, len: f32, midi: i32, vel: f32, track: u8| notes.push(Note { at, len, midi: midi as f32, vel, track });
    if which == 0 {
        let seq = [(0.0, 0), (1.0, 4), (2.0, 7)];
        for (t, s) in seq {
            n(t, 0.9, k + s + 12, 0.85, LEAD);
            n(t, 0.9, k + s, 0.6, PAD);
        }
        n(3.0, 10.0, k + 24, 1.0, LEAD);
        for s in [0, 4, 7, 12] {
            n(3.0, 10.0, k + s, 0.75, PAD);
        }
        n(3.0, 10.0, k - 24, 0.9, BASS);
        n(3.0, 1.0, 0, 1.0, KICK);
        n(3.0, 1.0, 0, 0.9, CRASH);
        for (i, s) in [0, 4, 7, 12, 16, 19].iter().enumerate() {
            n(3.5 + i as f64 * 0.5, 2.0, k + 24 + s, 0.55, ARP);
        }
        for i in 0..6 {
            n(i as f64 * 0.25, 0.5, 0, 0.35 + i as f32 * 0.08, TOM);
        }
    } else {
        let seq = [(0.0, 7, 3.4), (4.0, 6, 3.4), (8.0, 5, 3.4), (12.0, 4, 14.0)];
        for (t, s, l) in seq {
            n(t, l, k + s, 0.85, LEAD);
            n(t, l, k + s - 12, 0.5, PAD);
        }
        n(12.0, 14.0, k - 20, 0.8, BASS);
        n(12.0, 1.0, 0, 0.8, KICK);
    }
    notes.sort_by(|a, b| a.at.partial_cmp(&b.at).unwrap());
    Song { notes, len_steps: if which == 0 { 24.0 } else { 30.0 }, looping: false, bpm: if bpm > 0.0 { bpm } else { 110.0 }, key, bar: 16 }
}

fn stinger_patch(which: usize, track: u8) -> Patch {
    match (which, track) {
        (0, LEAD) => brass(),
        (0, PAD) => strings(),
        (0, BASS) => sub_bass(),
        (0, ARP) => celesta(),
        (0, KICK) => timpani(),
        (0, CRASH) => crash(),
        (0, TOM) => snare_soft(),
        (1, LEAD) => crate::inst::brass(),
        (1, PAD) => dark_pad(),
        (1, BASS) => sub_bass(),
        (1, KICK) => timpani(),
        _ => none(),
    }
}

const STINGER_LEVELS: [f32; NT] = [-8.0, -60.0, -9.0, -13.0, -16.0, -6.0, -60.0, -60.0, -60.0, -60.0, -16.0, -14.0];

pub const MUSIC_VOICES: usize = 56;

pub struct LofiFx {
    noise: Noise,
    lp: [Svf; 2],
    crackle: f32,
    rng: Rng,
    t: f32,
}

pub struct MusicPlayer {
    pub style: usize,
    pub seed: u64,
    pub key: i32,
    pub bpm: f32,
    pub song: Song,
    voices: Vec<Voice>,
    patches: [Patch; NT],
    levels: [f32; NT],
    thresholds: [f32; NT],
    pos: f64,
    next: usize,
    sps: f64,
    step_secs: f32,
    gains: [f32; NT],
    pub intensity: f32,
    fade: f32,
    fade_target: f32,
    fade_step: f32,
    pub done: bool,
    fs: f32,
    lofi: Option<LofiFx>,
    count: u64,
    pub solo: u32,
    pub trim: f32,
    ended_at: f32,
    elapsed: f32,
    pub max_start: f32,
    pub max_end: f32,
}

impl MusicPlayer {
    pub fn new(style: usize, key: Option<i32>, bpm: f32, seed: u64, fs: f32, intensity: f32, trim: f32) -> MusicPlayer {
        let mix = crate::trims::mix(style_name(style));
        MusicPlayer::with_mix(style, key, bpm, seed, fs, intensity, trim, mix)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn with_mix(style: usize, key: Option<i32>, bpm: f32, seed: u64, fs: f32, intensity: f32, trim: f32, mix: [f32; NT]) -> MusicPlayer {
        let song = compose(style, key, bpm, seed);
        let (patches, levels, thresholds, lofi) = if style < STYLES.len() {
            let st = &STYLES[style];
            let mut p = [Patch::new(); NT];
            for (i, f) in st.insts.iter().enumerate() {
                p[i] = f();
            }
            let mut lv = st.levels;
            for i in 0..NT {
                lv[i] += mix[i];
            }
            (p, lv, st.thresholds, st.lofi)
        } else {
            let w = style - STYLES.len();
            let mut p = [Patch::new(); NT];
            for (i, pp) in p.iter_mut().enumerate() {
                *pp = stinger_patch(w, i as u8);
            }
            (p, STINGER_LEVELS, [0.0; NT], false)
        };
        let bpm = song.bpm;
        let sps = bpm as f64 / 60.0 * 4.0 / fs as f64;
        let mut gains = [0f32; NT];
        for i in 0..NT {
            gains[i] = layer_target(intensity, thresholds[i]);
        }
        MusicPlayer {
            style,
            seed,
            key: song.key,
            bpm,
            song,
            voices: vec![Voice::idle(fs); MUSIC_VOICES],
            patches,
            levels,
            thresholds,
            pos: 0.0,
            next: 0,
            sps,
            step_secs: 15.0 / bpm,
            gains,
            intensity,
            fade: 0.0,
            fade_target: 1.0,
            fade_step: 1.0 / (0.05 * fs),
            done: false,
            fs,
            lofi: if lofi {
                let mut lp = [Svf::default(); 2];
                for f in lp.iter_mut() {
                    f.set(5200.0, 0.6, fs);
                }
                Some(LofiFx { noise: Noise::new(seed ^ 0xC4AC), lp, crackle: 0.0, rng: Rng::new(seed ^ 0x51), t: 0.0 })
            } else {
                None
            },
            count: 0,
            solo: 0,
            trim,
            ended_at: -1.0,
            elapsed: 0.0,
            max_start: 0.0,
            max_end: 0.0,
        }
    }

    pub fn delay_secs(&self) -> f32 {
        let beats = if self.style < STYLES.len() { STYLES[self.style].dly_beats } else { 0.75 };
        beats * 60.0 / self.bpm
    }

    pub fn loop_secs(&self) -> f32 {
        self.song.len_steps as f32 * self.step_secs
    }

    pub fn fade_in(&mut self, secs: f32) {
        self.fade = 0.0;
        self.fade_target = 1.0;
        self.fade_step = 1.0 / (secs.max(0.005) * self.fs);
    }

    pub fn fade_out(&mut self, secs: f32) {
        self.fade_target = 0.0;
        self.fade_step = 1.0 / (secs.max(0.005) * self.fs);
    }

    pub fn fading_out(&self) -> bool {
        self.fade_target == 0.0
    }

    pub fn set_intensity(&mut self, x: f32) {
        self.intensity = x.clamp(0.0, 1.0);
    }

    fn trigger(&mut self, n: Note) {
        let tr = n.track as usize;
        if self.solo != 0 && self.solo & (1 << tr) == 0 {
            return;
        }
        let target = layer_target(self.intensity, self.thresholds[tr]);
        if target <= 0.001 && self.gains[tr] <= 0.001 {
            return;
        }
        let patch = self.patches[tr];
        if patch.n == 0 {
            return;
        }
        let drum = tr >= KICK as usize;
        if tr == LEAD as usize || tr == BASS as usize || tr == COUNTER as usize {
            for v in self.voices.iter_mut() {
                if v.active && v.track == n.track {
                    v.release();
                }
            }
        }
        if tr == HAT as usize || tr == OHAT as usize {
            for v in self.voices.iter_mut() {
                if v.active && v.track == OHAT {
                    v.stop(0.012);
                }
            }
        }
        let slot = match self.voices.iter().position(|v| !v.active) {
            Some(i) => i,
            None => {
                let mut best = 0;
                let mut bs = f32::MAX;
                for (i, v) in self.voices.iter().enumerate() {
                    let s = v.level_hint() + if v.track == BASS || v.track == LEAD { 1.0 } else { 0.0 };
                    if s < bs {
                        bs = s;
                        best = i;
                    }
                }
                best
            }
        };
        self.count += 1;
        let (fmul, cmul) = if drum { (semis(n.midi), 1.0) } else { (midi_hz(n.midi), 1.0) };
        let gate = n.len * self.step_secs;
        let vel = n.vel.powf(1.4) * db(self.levels[tr]);
        let pan = track_pan(n.track, n.midi);
        let seed = mix(self.seed, self.count);
        let v = &mut self.voices[slot];
        v.start(patch, fmul, cmul, gate, vel, pan, seed);
        v.track = n.track;
        v.age = self.count;
    }

    pub fn render(&mut self, ml: &mut [f32], mr: &mut [f32], rv: &mut [f32], dl: &mut [f32], gain: f32) {
        let n = ml.len();
        let tc = (n as f32 / (1.4 * self.fs)).min(1.0);
        for i in 0..NT {
            let t = layer_target(self.intensity, self.thresholds[i]);
            self.gains[i] += (t - self.gains[i]) * tc * 3.0;
        }
        let mut drift = 1.0;
        if let Some(fx) = self.lofi.as_mut() {
            fx.t += n as f32 / self.fs;
            drift = 1.0 + 0.0022 * sin_turns(fx.t * 0.53) + 0.0007 * sin_turns(fx.t * 5.9);
        }
        let mut tl = [0f32; 128];
        let mut tr = [0f32; 128];
        let mut trv = [0f32; 128];
        let mut tdl = [0f32; 128];
        let mut start = 0usize;
        let len = self.song.len_steps;
        while start < n {
            let mut m = n - start;
            if self.ended_at < 0.0 {
                if self.next >= self.song.notes.len() && self.pos >= len {
                    if self.song.looping {
                        self.pos -= len;
                        self.next = 0;
                    } else {
                        self.ended_at = self.elapsed;
                    }
                }
                while self.next < self.song.notes.len() && self.song.notes[self.next].at <= self.pos {
                    let e = self.song.notes[self.next];
                    self.next += 1;
                    self.trigger(e);
                }
                if self.ended_at < 0.0 {
                    let target = if self.next < self.song.notes.len() { self.song.notes[self.next].at } else { len };
                    let d = ((target - self.pos) / self.sps).ceil().max(1.0) as usize;
                    m = m.min(d);
                }
            }
            tl[..m].fill(0.0);
            tr[..m].fill(0.0);
            trv[..m].fill(0.0);
            tdl[..m].fill(0.0);
            for v in self.voices.iter_mut() {
                if v.active {
                    v.drift = drift;
                    let g = self.gains[v.track as usize];
                    let fresh = v.t == 0;
                    v.render(&mut tl[..m], &mut tr[..m], &mut trv[..m], &mut tdl[..m], g);
                    if fresh {
                        self.max_start = self.max_start.max(v.first_abs);
                    }
                    if !v.active {
                        self.max_end = self.max_end.max(v.last_abs);
                    }
                }
            }
            for k in 0..m {
                let fg = self.fade_gain();
                let g = gain * fg * self.trim;
                let (mut a, mut b) = (tl[k], tr[k]);
                if let Some(fx) = self.lofi.as_mut() {
                    a = fx.lp[0].lp(a);
                    b = fx.lp[1].lp(b);
                    let hiss = fx.noise.pink() * 0.004;
                    if fx.crackle <= 0.0 && fx.rng.chance(9.0 / self.fs) {
                        fx.crackle = fx.rng.range(0.02, 0.09);
                    }
                    let c = if fx.crackle > 0.0 {
                        let x = fx.noise.white() * fx.crackle;
                        fx.crackle *= 0.6;
                        if fx.crackle < 0.002 {
                            fx.crackle = 0.0;
                        }
                        x
                    } else {
                        0.0
                    };
                    a += hiss + c;
                    b += hiss + c * 0.8;
                }
                ml[start + k] += a * g;
                mr[start + k] += b * g;
                rv[start + k] += trv[k] * g;
                dl[start + k] += tdl[k] * g;
            }
            self.pos += m as f64 * self.sps;
            self.elapsed += m as f32 / self.fs;
            start += m;
        }
        if self.ended_at >= 0.0 && self.voices.iter().all(|v| !v.active) {
            self.done = true;
        }
        if self.fade_target == 0.0 && self.fade <= 0.0 {
            self.done = true;
            for v in self.voices.iter_mut() {
                v.active = false;
            }
        }
    }

    #[inline]
    fn fade_gain(&mut self) -> f32 {
        if self.fade < self.fade_target {
            self.fade = (self.fade + self.fade_step).min(self.fade_target);
        } else if self.fade > self.fade_target {
            self.fade = (self.fade - self.fade_step).max(self.fade_target);
        }
        sin_turns(self.fade * 0.25)
    }

    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.active).count()
    }

}

fn layer_target(x: f32, th: f32) -> f32 {
    if th > 1.0 {
        return 0.0;
    }
    let y = ((x - th) / 0.12 + 1.0).clamp(0.0, 1.0);
    y * y * (3.0 - 2.0 * y)
}

fn track_pan(track: u8, midi: f32) -> f32 {
    match track {
        LEAD => 0.0,
        COUNTER => 0.25,
        BASS => 0.0,
        PAD => ((midi - 62.0) / 24.0).clamp(-0.5, 0.5),
        ARP => -0.3 + ((midi - 66.0) / 30.0).clamp(-0.3, 0.3),
        KICK => 0.0,
        SNARE => 0.05,
        HAT => 0.3,
        OHAT => 0.3,
        PERC => -0.35,
        CRASH => -0.2,
        TOM => 0.2,
        _ => 0.0,
    }
}
