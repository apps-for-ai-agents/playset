use naga::back::glsl;
use naga::valid::{Capabilities, ValidationFlags, Validator};

#[test]
fn shaders_validate_and_translate_to_webgl2() {
    let mut failures = Vec::new();
    for (name, src) in playset_render::shader_modules() {
        let module = match naga::front::wgsl::parse_str(&src) {
            Ok(m) => m,
            Err(e) => {
                failures.push(format!("{name}: parse: {}", e.emit_to_string(&src)));
                continue;
            }
        };
        let info = match Validator::new(ValidationFlags::all(), Capabilities::empty()).validate(&module) {
            Ok(i) => i,
            Err(e) => {
                failures.push(format!("{name}: validate: {}", e.emit_to_string(&src)));
                continue;
            }
        };
        for ep in module.entry_points.iter() {
            let options = glsl::Options { version: glsl::Version::Embedded { version: 300, is_webgl: true }, ..Default::default() };
            let po = glsl::PipelineOptions { shader_stage: ep.stage, entry_point: ep.name.clone(), multiview: None };
            let mut out = String::new();
            let res = glsl::Writer::new(&mut out, &module, &info, &options, &po, naga::proc::BoundsCheckPolicies::default()).and_then(|mut w| w.write().map(|_| ()));
            if let Err(e) = res {
                failures.push(format!("{name}::{}: glsl es 300: {e:?}", ep.name));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
