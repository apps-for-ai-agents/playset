use web_sys::HtmlCanvasElement;

const SHADER: &str = r#"
struct U { t: vec4<f32>, off: vec4<f32>, col: vec4<f32> }
@group(0) @binding(0) var<uniform> u: U;
struct O { @builtin(position) p: vec4<f32>, @location(0) c: vec3<f32> }
@vertex fn vs(@builtin(vertex_index) i: u32) -> O {
  var o: O;
  if (i < 3u) {
    let x = f32((i << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(i & 2u) * 2.0 - 1.0;
    o.p = vec4<f32>(x, y, 0.5, 1.0);
    let k = clamp(y * 0.5 + 0.5, 0.0, 1.0);
    o.c = mix(vec3<f32>(0.92, 0.48, 0.30), vec3<f32>(0.05, 0.07, 0.22), k);
  } else {
    let j = f32(i - 3u);
    let a = u.t.x * u.t.z + j * 2.0943951 + 1.5707963;
    o.p = vec4<f32>(cos(a) * 0.42 / u.t.y + u.off.x, sin(a) * 0.42 + u.off.y, 0.25, 1.0);
    o.c = u.col.rgb * (0.55 + 0.45 * j * 0.5);
  }
  return o;
}
@fragment fn fs(i: O) -> @location(0) vec4<f32> {
  var c = i.c;
  if (u.t.w > 0.5) { c = pow(c, vec3<f32>(0.4545)); }
  return vec4<f32>(c, 1.0);
}
"#;

pub struct Look {
    pub time: f32,
    pub offset: [f32; 2],
    pub color: [f32; 3],
    pub spin: f32,
}

pub struct Gfx {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    ubuf: wgpu::Buffer,
    bind: wgpu::BindGroup,
    encode: bool,
    pub backend: &'static str,
    pub info: String,
}

impl Gfx {
    pub async fn new(canvas: HtmlCanvasElement, prefer: &str) -> Result<Gfx, String> {
        let (w, h) = (canvas.width().max(1), canvas.height().max(1));
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = match prefer {
            "webgl2" => wgpu::Backends::GL,
            "webgpu" => wgpu::Backends::BROWSER_WEBGPU,
            _ => wgpu::Backends::BROWSER_WEBGPU | wgpu::Backends::GL,
        };
        let instance = if prefer == "webgpu" { wgpu::Instance::new(desc) } else { wgpu::util::new_instance_with_webgpu_detection(desc).await };
        let surface = instance.create_surface(wgpu::SurfaceTarget::Canvas(canvas)).map_err(|e| format!("canvas surface: {e}"))?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .map_err(|e| format!("no graphics adapter: {e}"))?;
        let ai = adapter.get_info();
        let backend = match ai.backend {
            wgpu::Backend::BrowserWebGpu => "webgpu",
            wgpu::Backend::Gl => "webgl2",
            _ => "other",
        };
        let base = if backend == "webgl2" { wgpu::Limits::downlevel_webgl2_defaults() } else { wgpu::Limits::default() };
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: None,
                required_features: wgpu::Features::empty(),
                required_limits: base.using_resolution(adapter.limits()),
                ..Default::default()
            })
            .await
            .map_err(|e| format!("device: {e}"))?;
        let mut config = surface.get_default_config(&adapter, w, h).ok_or("the canvas surface is not supported by this adapter")?;
        let caps = surface.get_capabilities(&adapter);
        if let Some(f) = caps.formats.iter().find(|f| !f.has_srgb_suffix()) {
            config.format = *f;
        }
        config.present_mode = wgpu::PresentMode::Fifo;
        surface.configure(&device, &config);
        let encode = !config.format.has_srgb_suffix();
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let ubuf = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 48, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                count: None,
            }],
        });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &bgl, entries: &[wgpu::BindGroupEntry { binding: 0, resource: ubuf.as_entire_binding() }] });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&bgl)], immediate_size: 0 });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&layout),
            vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format: config.format, blend: None, write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let info = format!("{} {} ({:?})", ai.name, ai.driver_info, config.format);
        Ok(Gfx { surface, device, queue, config, pipeline, ubuf, bind, encode, backend, info })
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        let (w, h) = (w.max(1), h.max(1));
        if w != self.config.width || h != self.config.height {
            self.config.width = w;
            self.config.height = h;
            self.surface.configure(&self.device, &self.config);
        }
    }

    pub fn render(&mut self, look: &Look) {
        let aspect = self.config.width as f32 / self.config.height as f32;
        let u = [
            look.time, aspect, look.spin, if self.encode { 1.0 } else { 0.0 },
            look.offset[0], look.offset[1], 0.0, 0.0,
            look.color[0], look.color[1], look.color[2], 1.0,
        ];
        let bytes: Vec<u8> = u.iter().flat_map(|v: &f32| v.to_le_bytes()).collect();
        self.queue.write_buffer(&self.ubuf, 0, &bytes);
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
            _ => return,
        };
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind, &[]);
            pass.draw(0..6, 0..1);
        }
        self.queue.submit([enc.finish()]);
        self.queue.present(frame);
    }
}
