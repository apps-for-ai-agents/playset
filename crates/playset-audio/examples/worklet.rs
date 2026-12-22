use playset_audio::{text, Mixer};
use std::cell::RefCell;

struct State {
    mixer: Mixer,
    cmd: Vec<u8>,
    out: Vec<f32>,
    tmp: Vec<f32>,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

#[no_mangle]
pub extern "C" fn psa_init(sample_rate: u32, seed: u32) {
    let mut mixer = Mixer::new(sample_rate);
    mixer.set_seed(seed as u64);
    STATE.with(|s| *s.borrow_mut() = Some(State { mixer, cmd: Vec::new(), out: Vec::new(), tmp: Vec::new() }));
}

#[no_mangle]
pub extern "C" fn psa_cmd_buf(len: usize) -> *mut u8 {
    STATE.with(|s| {
        let mut b = s.borrow_mut();
        let st = b.as_mut().expect("psa_init first");
        st.cmd.resize(len, 0);
        st.cmd.as_mut_ptr()
    })
}

#[no_mangle]
pub extern "C" fn psa_cmd(len: usize) -> u32 {
    STATE.with(|s| {
        let mut b = s.borrow_mut();
        let st = b.as_mut().expect("psa_init first");
        let n = len.min(st.cmd.len());
        let txt = String::from_utf8_lossy(&st.cmd[..n]).into_owned();
        let mut k = 0;
        for c in text::parse_all(&txt) {
            st.mixer.handle(&c);
            k += 1;
        }
        k
    })
}

#[no_mangle]
pub extern "C" fn psa_render(frames: usize) -> *const f32 {
    STATE.with(|s| {
        let mut b = s.borrow_mut();
        let st = b.as_mut().expect("psa_init first");
        st.out.resize(frames * 2, 0.0);
        st.tmp.resize(frames * 2, 0.0);
        let State { mixer, out, tmp, .. } = st;
        mixer.render(&mut tmp[..frames * 2]);
        for i in 0..frames {
            out[i] = tmp[i * 2];
            out[frames + i] = tmp[i * 2 + 1];
        }
        out.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn psa_peak() -> f32 {
    STATE.with(|s| s.borrow().as_ref().map(|st| st.mixer.stats.peak).unwrap_or(0.0))
}
