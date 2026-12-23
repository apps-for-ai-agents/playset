use playset_render::{wgpu, RenderOptions, Renderer};
use playset_scene::{flags, shapes, Anchor, Frame, HudItem, Instance, MeshData, Particle, PointLight, Vertex};

static GPU: std::sync::Mutex<()> = std::sync::Mutex::new(());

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
            m.vertices.push(Vertex { pos: *p, normal: *n, color: [0.8, 0.3, 0.2, 1.0], mat: [0.6, 0.0, 0.2, 1.0] });
        }
        m.indices.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
    }
    m
}

fn inst(pos: [f32; 3], scale: f32, tint: [f32; 4], fl: u32) -> Instance {
    Instance {
        mesh: 1,
        model: [[scale, 0.0, 0.0, 0.0], [0.0, scale, 0.0, 0.0], [0.0, 0.0, scale, 0.0], [pos[0], pos[1], pos[2], 1.0]],
        tint,
        emissive: 0.0,
        flags: fl,
    }
}

fn every_feature_frame() -> Frame {
    let mut f = Frame::default();
    f.env.water_level = Some(0.0);
    f.instances.push(inst([0.0, -0.5, 0.0], 20.0, [0.4, 0.7, 0.3, 1.0], flags::DEFAULT));
    f.instances.push(inst([0.0, 1.0, 0.0], 1.0, [1.0; 4], flags::DEFAULT | flags::OUTLINE | flags::WIND));
    f.instances.push(inst([2.0, 1.0, 0.0], 1.0, [0.3, 0.6, 1.0, 0.5], flags::DEFAULT));
    f.instances.push(inst([-2.0, 1.0, 0.0], 1.0, [1.0; 4], flags::UNLIT));
    f.instances.push(inst([0.0, 0.2, 3.0], 3.0, [0.2, 0.6, 0.8, 1.0], flags::WATER));
    f.instances.push(inst([1.0, 1.5, 1.5], 0.8, [0.6, 0.9, 1.0, 1.0], flags::DEFAULT | flags::GLASS));
    f.instances.push(inst([-1.0, 1.5, 1.5], 0.8, [1.0, 1.0, 1.0, 0.25], flags::DEFAULT | flags::FADE));
    f.lights.push(PointLight { pos: [0.0, 2.0, 1.0], color: [1.0, 0.7, 0.4], intensity: 5.0, range: 6.0 });
    for s in [shapes::SOFT, shapes::CUBE, shapes::SHARD, shapes::STREAK, shapes::RING, shapes::SMOKE] {
        f.particles.push(Particle { pos: [s as f32 - 2.0, 2.5, 1.0], vel: [1.0, 2.0, 0.0], size: 0.3, rot: 0.5, color: [1.0, 0.8, 0.5, 0.9], emissive: 1.0, shape: s });
    }
    f.hud.push(HudItem::Text { text: "Score 120".into(), anchor: Anchor::TopLeft, offset: [20.0, 20.0], size: 40.0, color: [1.0; 4], shadow: true, align: Anchor::TopLeft });
    f.hud.push(HudItem::Rect { anchor: Anchor::Bottom, offset: [0.0, -10.0], size: [300.0, 60.0], color: [0.1, 0.1, 0.2, 0.6], radius: 12.0 });
    f.hud.push(HudItem::Bar { anchor: Anchor::TopRight, offset: [-20.0, 20.0], size: [200.0, 18.0], value: 0.6, color: [0.4, 0.9, 0.5, 1.0], back: [0.0, 0.0, 0.0, 0.5], radius: 9.0 });
    f.hud.push(HudItem::WorldText { pos: [0.0, 2.0, 0.0], text: "Hi".into(), size: 24.0, color: [1.0; 4] });
    f.hud.push(HudItem::WorldBar { pos: [0.0, 1.6, 0.0], width: 1.2, value: 0.5, color: [0.9, 0.3, 0.3, 1.0] });
    f.camera.eye = [0.0, 5.0, 10.0];
    f.time = 1.0;
    f
}

fn render_with(backends: wgpu::Backends) -> Option<(String, Vec<u8>)> {
    let _gpu = GPU.lock().unwrap_or_else(|e| e.into_inner());
    let opts = RenderOptions { backends: Some(backends), webgl2_limits: true, ..Default::default() };
    let mut r = match Renderer::new_offscreen_blocking(320, 180, opts) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("skipping {backends:?}: {e}");
            return None;
        }
    };
    r.upload_mesh(1, &cube());
    let f = every_feature_frame();
    r.render(&f);
    r.render(&f);
    Some((r.backend_name(), r.capture()))
}

fn check(name: &str, img: &[u8]) {
    assert_eq!(img.len(), 320 * 180 * 4, "{name}");
    let mut lo = [255u8; 3];
    let mut hi = [0u8; 3];
    for px in img.chunks(4) {
        for c in 0..3 {
            lo[c] = lo[c].min(px[c]);
            hi[c] = hi[c].max(px[c]);
        }
    }
    assert!((0..3).any(|c| hi[c] - lo[c] > 40), "{name}: image is flat {lo:?}..{hi:?}");
}

#[test]
fn gl_backend_creates_every_pipeline_and_renders() {
    if std::env::var("PLAYSET_REQUIRE_GL").is_err() && std::env::var("PLAYSET_TRY_GL").is_err() {
        eprintln!("set PLAYSET_TRY_GL=1 (or PLAYSET_REQUIRE_GL=1) to run the GL backend test");
        return;
    }
    match render_with(wgpu::Backends::GL) {
        Some((name, img)) => {
            eprintln!("GL backend: {name}");
            check(&name, &img);
        }
        None => assert!(std::env::var("PLAYSET_REQUIRE_GL").is_err(), "no GL adapter"),
    }
}

#[test]
fn primary_backend_renders_every_feature() {
    if let Some((name, img)) = render_with(wgpu::Backends::PRIMARY) {
        eprintln!("primary backend: {name}");
        check(&name, &img);
    }
}

fn glass_frame(glass: bool) -> Frame {
    let mut f = Frame::default();
    f.instances.push(inst([0.0, 1.0, -5.0], 8.0, [0.2, 3.0, 0.5, 1.0], flags::UNLIT));
    let fl = if glass { flags::DEFAULT | flags::GLASS } else { flags::DEFAULT };
    let tint = if glass { [1.0, 8.0 / 3.0, 4.0, 1.0] } else { [1.0; 4] };
    f.instances.push(inst([0.0, 1.0, 0.0], 1.5, tint, fl));
    f.camera.eye = [0.0, 1.0, 6.0];
    f.camera.target = [0.0, 1.0, 0.0];
    f
}

fn centre_block(backends: wgpu::Backends, f: &Frame) -> Option<Vec<[u8; 3]>> {
    let _gpu = GPU.lock().unwrap_or_else(|e| e.into_inner());
    let opts = RenderOptions { backends: Some(backends), webgl2_limits: true, ..Default::default() };
    let mut r = Renderer::new_offscreen_blocking(320, 180, opts).ok()?;
    r.upload_mesh(1, &cube());
    r.render(f);
    r.render(f);
    let img = r.capture();
    let mut out = vec![];
    for y in 86..94 {
        for x in 156..164 {
            let i = (y * 320 + x) * 4;
            out.push([img[i], img[i + 1], img[i + 2]]);
        }
    }
    Some(out)
}

fn faded_frame() -> Frame {
    let mut f = glass_frame(false);
    f.instances[1].tint = [1.0, 1.0, 1.0, 0.25];
    f.instances[1].flags = flags::DEFAULT | flags::FADE;
    f
}

fn check_fade(backends: wgpu::Backends) {
    let Some(px) = centre_block(backends, &faded_frame()) else {
        assert!(backends != wgpu::Backends::GL || std::env::var("PLAYSET_REQUIRE_GL").is_err(), "no GL adapter");
        return;
    };
    let wall = px.iter().filter(|p| p[1] > p[0] && p[1] > p[2]).count();
    let cube = px.iter().filter(|p| p[0] > p[1]).count();
    assert_eq!(wall + cube, 64, "{backends:?}: a faded cube is drawn or not per pixel, never blended: {px:?}");
    assert_eq!(cube, 16, "{backends:?}: a cube faded to 0.25 should cover a quarter of the pixels, got {cube} of 64");
}

#[test]
fn faded_occluders_dither_over_what_is_behind() {
    check_fade(wgpu::Backends::PRIMARY);
    if std::env::var("PLAYSET_REQUIRE_GL").is_ok() || std::env::var("PLAYSET_TRY_GL").is_ok() {
        check_fade(wgpu::Backends::GL);
    }
}

fn centre_pixel(backends: wgpu::Backends, f: &Frame) -> Option<[u8; 3]> {
    let _gpu = GPU.lock().unwrap_or_else(|e| e.into_inner());
    let opts = RenderOptions { backends: Some(backends), webgl2_limits: true, ..Default::default() };
    let mut r = Renderer::new_offscreen_blocking(320, 180, opts).ok()?;
    r.upload_mesh(1, &cube());
    r.render(f);
    r.render(f);
    let img = r.capture();
    let i = (90 * 320 + 160) * 4;
    Some([img[i], img[i + 1], img[i + 2]])
}

fn check_glass(backends: wgpu::Backends) {
    let (Some(glass), Some(solid)) = (centre_pixel(backends, &glass_frame(true)), centre_pixel(backends, &glass_frame(false))) else {
        assert!(backends != wgpu::Backends::GL || std::env::var("PLAYSET_REQUIRE_GL").is_err(), "no GL adapter");
        return;
    };
    assert!(solid[0] > solid[1], "{backends:?}: the solid cube should look red, got {solid:?}");
    assert!(glass[1] > glass[0] && glass[1] > glass[2], "{backends:?}: the green wall should show through the glass, got {glass:?}");
}

#[test]
fn glass_shows_what_is_behind_it() {
    check_glass(wgpu::Backends::PRIMARY);
    if std::env::var("PLAYSET_REQUIRE_GL").is_ok() || std::env::var("PLAYSET_TRY_GL").is_ok() {
        check_glass(wgpu::Backends::GL);
    }
}
