use playset_render::{wgpu, RenderOptions, Renderer};
use playset_scene::{flags, Anchor, Frame, HudItem, Instance, MeshData, Vertex};

static GPU: std::sync::Mutex<()> = std::sync::Mutex::new(());

const W: u32 = 640;
const H: u32 = 360;

fn cube() -> MeshData {
    let mut m = MeshData::default();
    let faces: [([f32; 3], [[f32; 3]; 4]); 6] = [
        ([1.0, 0.0, 0.0], [[0.5, -0.5, -0.5], [0.5, 0.5, -0.5], [0.5, 0.5, 0.5], [0.5, -0.5, 0.5]]),
        ([-1.0, 0.0, 0.0], [[-0.5, -0.5, 0.5], [-0.5, 0.5, 0.5], [-0.5, 0.5, -0.5], [-0.5, -0.5, -0.5]]),
        ([0.0, 1.0, 0.0], [[-0.5, 0.5, -0.5], [-0.5, 0.5, 0.5], [0.5, 0.5, 0.5], [0.5, 0.5, -0.5]]),
        ([0.0, -1.0, 0.0], [[-0.5, -0.5, 0.5], [-0.5, -0.5, -0.5], [0.5, -0.5, -0.5], [0.5, -0.5, 0.5]]),
        ([0.0, 0.0, 1.0], [[-0.5, -0.5, 0.5], [0.5, -0.5, 0.5], [0.5, 0.5, 0.5], [-0.5, 0.5, 0.5]]),
        ([0.0, 0.0, -1.0], [[0.5, -0.5, -0.5], [-0.5, -0.5, -0.5], [-0.5, 0.5, -0.5], [0.5, 0.5, -0.5]]),
    ];
    for (n, q) in faces.iter() {
        let b = m.vertices.len() as u32;
        for p in q.iter() {
            m.vertices.push(Vertex { pos: *p, normal: *n, color: [0.5, 0.5, 0.5, 1.0], mat: [0.8, 0.0, 0.0, 1.0] });
        }
        m.indices.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
    }
    m
}

fn base_frame() -> Frame {
    let mut f = Frame::default();
    let s = 40.0;
    f.instances.push(Instance {
        mesh: 1,
        model: [[s, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, s, 0.0], [0.0, -0.5, 0.0, 1.0]],
        tint: [0.35, 0.55, 0.3, 1.0],
        emissive: 0.0,
        flags: flags::DEFAULT,
    });
    f.camera.eye = [0.0, 3.0, 10.0];
    f.camera.target = [0.0, 1.0, 0.0];
    f.time = 1.0;
    f
}

fn renderer(backends: wgpu::Backends) -> Option<Renderer> {
    let opts = RenderOptions { backends: Some(backends), ..Default::default() };
    match Renderer::new_offscreen_blocking(W, H, opts) {
        Ok(mut r) => {
            r.upload_mesh(1, &cube());
            r.render(&base_frame());
            Some(r)
        }
        Err(e) => {
            eprintln!("skipping {backends:?}: {e}");
            None
        }
    }
}

fn shot(r: &mut Renderer, hud: Vec<HudItem>) -> Vec<u8> {
    let mut f = base_frame();
    f.hud = hud;
    r.render(&f);
    r.capture()
}

struct Diff {
    count: u32,
    x0: u32,
    y0: u32,
    x1: u32,
    y1: u32,
}

fn diff(a: &[u8], b: &[u8]) -> Diff {
    let mut d = Diff { count: 0, x0: W, y0: H, x1: 0, y1: 0 };
    for y in 0..H {
        for x in 0..W {
            let i = ((y * W + x) * 4) as usize;
            let delta = (0..3).map(|c| (a[i + c] as i32 - b[i + c] as i32).abs()).max().unwrap_or(0);
            if delta > 24 {
                d.count += 1;
                d.x0 = d.x0.min(x);
                d.y0 = d.y0.min(y);
                d.x1 = d.x1.max(x);
                d.y1 = d.y1.max(y);
            }
        }
    }
    d
}

fn px(img: &[u8], x: u32, y: u32) -> [u8; 3] {
    let i = ((y * W + x) * 4) as usize;
    [img[i], img[i + 1], img[i + 2]]
}

fn inside(name: &str, d: &Diff, min_count: u32, area: [u32; 4]) {
    assert!(d.count >= min_count, "{name}: only {} pixels changed", d.count);
    assert!(
        d.x0 >= area[0] && d.y0 >= area[1] && d.x1 <= area[2] && d.y1 <= area[3],
        "{name}: changed pixels span {}..{} x {}..{}, expected inside {area:?}",
        d.x0,
        d.x1,
        d.y0,
        d.y1
    );
}

fn u(v: f32) -> u32 {
    v.max(0.0).round() as u32
}

fn check_every_hud_kind(r: &mut Renderer) {
    let k = r.hud_scale();
    let (w, h) = (W as f32, H as f32);
    let base = shot(r, Vec::new());
    let again = shot(r, Vec::new());
    assert_eq!(diff(&base, &again).count, 0, "rendering the same frame twice must give the same image");

    let text = shot(r, vec![HudItem::Text { text: "Score 120".into(), anchor: Anchor::TopLeft, offset: [40.0, 40.0], size: 72.0, color: [1.0; 4], shadow: true, align: Anchor::TopLeft }]);
    let d = diff(&base, &text);
    inside("text", &d, 150, [u(20.0 * k), u(20.0 * k), u(40.0 * k + 9.0 * 0.75 * 72.0 * k), u(40.0 * k + 1.4 * 72.0 * k)]);
    assert!((d.x1 - d.x0) as f32 > 200.0 * k, "text: changed width {} too small for 9 glyphs", d.x1 - d.x0);

    let plain = shot(r, vec![HudItem::Text { text: "Go!".into(), anchor: Anchor::Center, offset: [0.0, 0.0], size: 90.0, color: [1.0, 0.85, 0.2, 1.0], shadow: false, align: Anchor::Center }]);
    inside("plain text", &diff(&base, &plain), 100, [u(w / 2.0 - 110.0 * k), u(h / 2.0 - 60.0 * k), u(w / 2.0 + 110.0 * k), u(h / 2.0 + 60.0 * k)]);

    let rect = shot(r, vec![HudItem::Rect { anchor: Anchor::Right, offset: [-30.0, 0.0], size: [150.0, 150.0], color: [1.0, 0.0, 0.0, 1.0], radius: 20.0 }]);
    let d = diff(&base, &rect);
    let (rx0, ry0) = (w - 180.0 * k, h / 2.0 - 75.0 * k);
    inside("rect", &d, u(150.0 * k * 150.0 * k * 0.8), [u(rx0 - 3.0), u(ry0 - 3.0), u(w - 30.0 * k + 2.0), u(h / 2.0 + 75.0 * k + 3.0)]);
    let c = px(&rect, u(w - 105.0 * k), H / 2);
    assert!(c[0] > 200 && c[1] < 40 && c[2] < 40, "rect: centre pixel {c:?} is not red");
    let (cx, cy) = (rx0.ceil() as u32, ry0.ceil() as u32);
    assert_eq!(px(&rect, cx, cy), px(&base, cx, cy), "rect: the rounded corner must stay transparent");

    let bar = shot(r, vec![HudItem::Bar { anchor: Anchor::BottomLeft, offset: [30.0, -30.0], size: [300.0, 30.0], value: 0.5, color: [0.1, 1.0, 0.1, 1.0], back: [0.0, 0.0, 0.0, 1.0], radius: 15.0 }]);
    let d = diff(&base, &bar);
    inside("bar", &d, u(300.0 * k * 30.0 * k * 0.8), [u(30.0 * k - 7.0), u(h - 60.0 * k - 4.0), u(330.0 * k + 7.0), u(h - 30.0 * k + 6.0)]);
    let fill = px(&bar, u(30.0 * k + 75.0 * k), u(h - 45.0 * k));
    let back = px(&bar, u(30.0 * k + 225.0 * k), u(h - 45.0 * k));
    assert!(fill[1] > 150 && fill[1] > fill[0] + 60, "bar: fill pixel {fill:?} is not green");
    assert!(back.iter().all(|&v| v < 30), "bar: empty part {back:?} is not the dark back colour");

    let wt = shot(r, vec![HudItem::WorldText { pos: [0.0, 1.0, 0.0], text: "Hi".into(), size: 60.0, color: [1.0; 4] }]);
    let d = diff(&base, &wt);
    inside("world text", &d, 60, [u(w / 2.0 - 120.0 * k), u(h / 2.0 - 60.0 * k - 12.0), u(w / 2.0 + 120.0 * k), H / 2 + 8]);
    let cx = (d.x0 + d.x1) / 2;
    assert!(cx.abs_diff(W / 2) <= 6, "world text: centred at x {cx}, expected {}", W / 2);

    let wb = shot(r, vec![HudItem::WorldBar { pos: [0.0, 1.0, 0.0], width: 1.2, value: 0.5, color: [0.9, 0.3, 0.3, 1.0] }]);
    let d = diff(&base, &wb);
    inside("world bar", &d, 40, [W / 2 - 80, u(h / 2.0 - 14.0 * k - 8.0), W / 2 + 80, H / 2 + 8]);
    let cx = (d.x0 + d.x1) / 2;
    assert!(cx.abs_diff(W / 2) <= 6, "world bar: centred at x {cx}, expected {}", W / 2);

    let behind = shot(r, vec![HudItem::WorldText { pos: [0.0, 1.0, 20.0], text: "Behind".into(), size: 60.0, color: [1.0; 4] }]);
    assert_eq!(diff(&base, &behind).count, 0, "world text behind the camera must not draw");

    let faded = shot(r, vec![HudItem::Text { text: "Hidden".into(), anchor: Anchor::Center, offset: [0.0, 0.0], size: 80.0, color: [1.0, 1.0, 1.0, 0.0], shadow: true, align: Anchor::Center }]);
    assert_eq!(diff(&base, &faded).count, 0, "fully transparent text must not draw");
}

#[test]
fn every_hud_item_kind_draws_where_it_should() {
    let _gpu = GPU.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(mut r) = renderer(wgpu::Backends::PRIMARY) {
        eprintln!("hud test on {}", r.backend_name());
        check_every_hud_kind(&mut r);
    }
}

#[test]
fn every_hud_item_kind_draws_on_gl() {
    let _gpu = GPU.lock().unwrap_or_else(|e| e.into_inner());
    if std::env::var("PLAYSET_REQUIRE_GL").is_err() && std::env::var("PLAYSET_TRY_GL").is_err() {
        return;
    }
    match renderer(wgpu::Backends::GL) {
        Some(mut r) => {
            eprintln!("hud test on {}", r.backend_name());
            check_every_hud_kind(&mut r);
        }
        None => assert!(std::env::var("PLAYSET_REQUIRE_GL").is_err(), "no GL adapter"),
    }
}

#[test]
fn measure_text_scales_with_size() {
    let _gpu = GPU.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(r) = renderer(wgpu::Backends::PRIMARY) {
        let a = r.measure_text("Lap 2/3", 20.0);
        let b = r.measure_text("Lap 2/3", 40.0);
        assert!(a[0] > 40.0 && a[0] < 120.0, "width {a:?}");
        assert!((b[0] / a[0] - 2.0).abs() < 0.01, "{a:?} {b:?}");
        let two = r.measure_text("a\nb", 20.0);
        assert!(two[1] > a[1] * 1.9, "two lines {two:?} vs one {a:?}");
    }
}
