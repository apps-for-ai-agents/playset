use playset_core::{ops, Core, CoreOptions, Val};
use playset_render::{RenderOptions, Renderer};

fn call(core: &mut Core, name: &str, args: &str) -> Val {
    let v: serde_json::Value = serde_json::from_str(args).unwrap();
    let list: Vec<Val> = v.as_array().unwrap().iter().map(Val::from_json).collect();
    ops::call_named(core, name, &list).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "native.png".into());
    let (w, h) = (1280u32, 720u32);
    let mut core = Core::with_options(&CoreOptions { seed: 1, skip_title: true, ..CoreOptions::default() });
    core.viewport = [w as f32, h as f32];
    call(&mut core, "title", r#"["Marble Garden"]"#);
    call(&mut core, "world", r#"[{"sky":"sunset","fog":0.5}]"#);
    let ball = call(&mut core, "spawn", r#"["sphere",{"at":[0,2,0],"radius":0.6,"color":"crimson","control":"marble","tag":"player"}]"#);
    call(&mut core, "camera", &format!(r#"["follow",{},{{"distance":9,"height":4.5}}]"#, ball.num().unwrap()));
    let colors = ["gold", "mint", "sky", "rose", "violet", "orange"];
    for i in 0..18 {
        let a = i as f64 / 18.0 * std::f64::consts::TAU;
        let r = 7.0 + (i % 3) as f64 * 2.5;
        call(&mut core, "spawn", &format!(r#"["box",{{"at":[{},{},{}],"size":[1.2,{},1.2],"color":"{}","body":"static"}}]"#, a.cos() * r, 0.6 + (i % 4) as f64 * 0.4, a.sin() * r, 1.2 + (i % 4) as f64 * 0.8, colors[i % 6]));
    }
    if std::env::var("WITH_PROPS").is_ok() {
        for i in 0..8 {
            let a = i as f64 / 8.0 * std::f64::consts::TAU + 0.2;
            call(&mut core, "spawn", &format!(r#"["cylinder",{{"at":[{},0.4,{}],"radius":0.35,"height":0.8,"color":"cream","body":"static"}}]"#, a.cos() * 3.5, a.sin() * 3.5));
        }
        call(&mut core, "spawn", r#"["ramp",{"at":[0,0.5,-6],"size":[3,1,4],"color":"stone","body":"static"}]"#);
    }
    call(&mut core, "light", r#"[[0,2.5,0],{"color":"amber","intensity":4,"range":9}]"#);
    core.finish_load();
    let mut r = Renderer::new_offscreen_blocking(w, h, RenderOptions::default()).unwrap();
    println!("{}", r.backend_name());
    for step in 0..60 {
        core.begin_step();
        core.end_step();
        if step == 0 || step == 59 {
            for (id, m) in core.take_new_meshes() {
                r.upload_mesh(id, &m);
            }
            let f = core.frame();
            println!("step {step}: camera eye {:?} target {:?} instances {} exposure {} sun {}", f.camera.eye, f.camera.target, f.instances.len(), f.env.exposure, f.env.sun_intensity);
            r.render(&f);
        }
    }
    let rgba = r.capture();
    let file = std::fs::File::create(&out).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&rgba).unwrap();
    let n = rgba.len() / 4;
    let mean: [f64; 3] = [0, 1, 2].map(|c| rgba.chunks(4).map(|p| p[c] as f64).sum::<f64>() / n as f64);
    println!("wrote {out}, mean rgb {mean:?}");
}
