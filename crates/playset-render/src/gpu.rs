use crate::builtin;
use crate::prep::{self, Batch, InstRaw, MeshBounds, PartRaw, PrepSettings, Prepared, CASCADES};
use crate::FrameStats;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use playset_scene::{Frame, MeshData, MeshId, Vertex};
use std::borrow::Cow;
use std::collections::HashMap;

const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const NORMAL_FMT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const AO_FMT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const CAPTURE_FMT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const INST_STRIDE: u64 = std::mem::size_of::<InstRaw>() as u64;
const PART_STRIDE: u64 = std::mem::size_of::<PartRaw>() as u64;
const BLOOM_LEVELS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tonemap {
    AgX,
    Neutral,
    Aces,
}

#[derive(Clone, Debug)]
pub struct RenderOptions {
    pub msaa: u32,
    pub shadow_size: u32,
    pub ssao: bool,
    pub bloom: bool,
    pub tonemap: Tonemap,
    pub warmth: f32,
    pub webgl2_limits: bool,
    pub backends: Option<wgpu::Backends>,
    pub profile: bool,
    pub vsync: bool,
}

impl Default for RenderOptions {
    fn default() -> Self {
        RenderOptions {
            msaa: 4,
            shadow_size: 2048,
            ssao: true,
            bloom: true,
            tonemap: Tonemap::Neutral,
            warmth: 0.05,
            webgl2_limits: true,
            backends: None,
            profile: false,
            vsync: true,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct GpuTimings {
    pub passes: Vec<(String, f64)>,
    pub total_ms: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PostRaw {
    fade: [f32; 4],
    grade: [f32; 4],
    opts: [f32; 4],
    extra: [f32; 4],
}

struct GpuMesh {
    vbuf: wgpu::Buffer,
    ibuf: wgpu::Buffer,
    nbuf: wgpu::Buffer,
    index_count: u32,
    bounds: MeshBounds,
}

struct DynBuf {
    buf: wgpu::Buffer,
    cap: u64,
    usage: wgpu::BufferUsages,
    label: &'static str,
}

impl DynBuf {
    fn new(device: &wgpu::Device, label: &'static str, usage: wgpu::BufferUsages, cap: u64) -> Self {
        let buf = device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: cap, usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        DynBuf { buf, cap, usage, label }
    }
    fn write(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, data: &[u8]) {
        let need = (data.len() as u64).max(16);
        if need > self.cap {
            let mut cap = self.cap.max(1024);
            while cap < need {
                cap *= 2;
            }
            self.buf = device.create_buffer(&wgpu::BufferDescriptor { label: Some(self.label), size: cap, usage: self.usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
            self.cap = cap;
        }
        if !data.is_empty() {
            queue.write_buffer(&self.buf, 0, data);
        }
    }
}

struct Targets {
    msaa_color: Option<wgpu::TextureView>,
    hdr: wgpu::TextureView,
    hdr_tex: wgpu::Texture,
    scene_copy: wgpu::Texture,
    depth: wgpu::TextureView,
    pre_depth: wgpu::TextureView,
    pre_normal: wgpu::TextureView,
    ao_raw: wgpu::TextureView,
    ao: wgpu::TextureView,
    bloom: Vec<wgpu::TextureView>,
    bloom_sizes: Vec<(u32, u32)>,
    output: Option<(wgpu::Texture, wgpu::TextureView)>,
    full_bg: wgpu::BindGroup,
    ssao_bg: wgpu::BindGroup,
    blur_bg: wgpu::BindGroup,
    bloom_down_bgs: Vec<wgpu::BindGroup>,
    bloom_up_bgs: Vec<wgpu::BindGroup>,
    post_bg: wgpu::BindGroup,
}

struct Pipes {
    shadow: wgpu::RenderPipeline,
    prepass: wgpu::RenderPipeline,
    main: wgpu::RenderPipeline,
    trans: wgpu::RenderPipeline,
    outline: wgpu::RenderPipeline,
    water: wgpu::RenderPipeline,
    sky: wgpu::RenderPipeline,
    particles: wgpu::RenderPipeline,
    ssao: wgpu::RenderPipeline,
    blur: wgpu::RenderPipeline,
    bloom_first: wgpu::RenderPipeline,
    bloom_down: wgpu::RenderPipeline,
    bloom_up: wgpu::RenderPipeline,
    post_out: wgpu::RenderPipeline,
    post_capture: wgpu::RenderPipeline,
    hud_out: wgpu::RenderPipeline,
    hud_capture: wgpu::RenderPipeline,
    glass: wgpu::RenderPipeline,
}

struct Layouts {
    lite: wgpu::BindGroupLayout,
    full: wgpu::BindGroupLayout,
    ssao: wgpu::BindGroupLayout,
    bloom: wgpu::BindGroupLayout,
    post: wgpu::BindGroupLayout,
    hud: wgpu::BindGroupLayout,
}

struct Profiler {
    set: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    read: wgpu::Buffer,
    names: Vec<&'static str>,
    period: f32,
    pending: bool,
}

enum Output {
    Offscreen,
    Surface { surface: wgpu::Surface<'static>, config: wgpu::SurfaceConfiguration },
}

pub struct Gpu {
    pub opts: RenderOptions,
    device: wgpu::Device,
    queue: wgpu::Queue,
    info: wgpu::AdapterInfo,
    out: Output,
    out_format: wgpu::TextureFormat,
    out_encode: bool,
    hdr_format: wgpu::TextureFormat,
    samples: u32,
    width: u32,
    height: u32,
    layouts: Layouts,
    pipes: Pipes,
    linear_clamp: wgpu::Sampler,
    shadow_samp: wgpu::Sampler,
    shadow_tex: wgpu::Texture,
    shadow_layers: Vec<wgpu::TextureView>,
    shadow_array: wgpu::TextureView,
    globals_buf: wgpu::Buffer,
    cascade_bufs: Vec<wgpu::Buffer>,
    lite_bgs: Vec<wgpu::BindGroup>,
    bloom_params: wgpu::Buffer,
    bloom_up_params: wgpu::Buffer,
    post_buf: wgpu::Buffer,
    targets: Targets,
    meshes: HashMap<MeshId, GpuMesh>,
    bounds: HashMap<MeshId, MeshBounds>,
    inst_buf: DynBuf,
    part_buf: DynBuf,
    profiler: Option<Profiler>,
    last_post: PostRaw,
    ao_cleared: bool,
    font: crate::hud::Font,
    hud_u_out: wgpu::Buffer,
    hud_u_cap: wgpu::Buffer,
    hud_bg_out: wgpu::BindGroup,
    hud_bg_cap: wgpu::BindGroup,
    hud_buf: DynBuf,
    hud_count: u32,
}

fn tex(device: &wgpu::Device, label: &str, w: u32, h: u32, format: wgpu::TextureFormat, samples: u32, usage: wgpu::TextureUsages) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: w.max(1), height: h.max(1), depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: samples,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

fn view(t: &wgpu::Texture) -> wgpu::TextureView {
    t.create_view(&wgpu::TextureViewDescriptor::default())
}

fn bgl_entry(binding: u32, vis: wgpu::ShaderStages, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry { binding, visibility: vis, ty, count: None }
}

fn uniform_ty() -> wgpu::BindingType {
    wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }
}

fn tex_ty(filterable: bool) -> wgpu::BindingType {
    wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }
}

fn depth_ty(dim: wgpu::TextureViewDimension) -> wgpu::BindingType {
    wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: dim, multisampled: false }
}

fn vertex_layouts() -> (Vec<wgpu::VertexAttribute>, Vec<wgpu::VertexAttribute>, Vec<wgpu::VertexAttribute>) {
    let v = vec![
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 0, shader_location: 0 },
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 12, shader_location: 1 },
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 24, shader_location: 2 },
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 40, shader_location: 3 },
    ];
    let i = vec![
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 0, shader_location: 4 },
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 16, shader_location: 5 },
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 32, shader_location: 6 },
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 48, shader_location: 7 },
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 64, shader_location: 8 },
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 80, shader_location: 9 },
    ];
    let n = vec![wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 0, shader_location: 10 }];
    (v, i, n)
}

fn shader(device: &wgpu::Device, label: &str, parts: &[&str]) -> wgpu::ShaderModule {
    let src: String = parts.concat();
    device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(label), source: wgpu::ShaderSource::Wgsl(Cow::Owned(src)) })
}

const COMMON: &str = include_str!("shaders/common.wgsl");
const BINDINGS: &str = include_str!("shaders/bindings.wgsl");
const DEPTH_SRC: &str = include_str!("shaders/depth.wgsl");
const MESH_SRC: &str = include_str!("shaders/mesh.wgsl");
const SKY_SRC: &str = include_str!("shaders/sky.wgsl");
const SSAO_SRC: &str = include_str!("shaders/ssao.wgsl");
const BLOOM_SRC: &str = include_str!("shaders/bloom.wgsl");
const POST_SRC: &str = include_str!("shaders/post.wgsl");
const PARTICLES_SRC: &str = include_str!("shaders/particles.wgsl");
const HUD_SRC: &str = include_str!("shaders/hud.wgsl");

pub fn shader_modules() -> Vec<(&'static str, String)> {
    vec![
        ("depth", [COMMON, DEPTH_SRC].concat()),
        ("mesh", [COMMON, BINDINGS, MESH_SRC].concat()),
        ("sky", [COMMON, BINDINGS, SKY_SRC].concat()),
        ("particles", [COMMON, BINDINGS, PARTICLES_SRC].concat()),
        ("ssao", [COMMON, SSAO_SRC].concat()),
        ("bloom", BLOOM_SRC.to_string()),
        ("post", POST_SRC.to_string()),
        ("hud", HUD_SRC.to_string()),
    ]
}

struct PipeCtx<'a> {
    device: &'a wgpu::Device,
    hdr: wgpu::TextureFormat,
    samples: u32,
}

impl Gpu {
    async fn from_adapter(
        adapter: wgpu::Adapter,
        surface: Option<wgpu::Surface<'static>>,
        width: u32,
        height: u32,
        opts: RenderOptions,
    ) -> Result<Gpu, String> {
        let info = adapter.get_info();
        let mut features = wgpu::Features::empty();
        let af = adapter.features();
        if opts.profile && af.contains(wgpu::Features::TIMESTAMP_QUERY) && af.contains(wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS) {
            features |= wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS;
        }
        let limits = if opts.webgl2_limits {
            wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits())
        } else {
            adapter.limits()
        };
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("playset"),
                required_features: features,
                required_limits: limits,
                memory_hints: wgpu::MemoryHints::Performance,
                ..Default::default()
            })
            .await
            .map_err(|e| format!("request_device failed: {e}"))?;

        let hdr_candidates = [wgpu::TextureFormat::Rgba16Float, wgpu::TextureFormat::Rgba8Unorm];
        let mut hdr_format = wgpu::TextureFormat::Rgba8Unorm;
        for f in hdr_candidates {
            let ff = adapter.get_texture_format_features(f);
            if ff.allowed_usages.contains(wgpu::TextureUsages::RENDER_ATTACHMENT) && ff.flags.contains(wgpu::TextureFormatFeatureFlags::FILTERABLE) && ff.flags.contains(wgpu::TextureFormatFeatureFlags::BLENDABLE) {
                hdr_format = f;
                break;
            }
        }
        let mut samples = if opts.msaa >= 4 { 4 } else { 1 };
        if samples > 1 {
            let hf = adapter.get_texture_format_features(hdr_format);
            let df = adapter.get_texture_format_features(DEPTH);
            if !hf.flags.contains(wgpu::TextureFormatFeatureFlags::MULTISAMPLE_X4)
                || !hf.flags.contains(wgpu::TextureFormatFeatureFlags::MULTISAMPLE_RESOLVE)
                || !df.flags.contains(wgpu::TextureFormatFeatureFlags::MULTISAMPLE_X4)
            {
                samples = 1;
            }
        }

        let (out, out_format) = match surface {
            Some(surface) => {
                let caps = surface.get_capabilities(&adapter);
                let pick = caps
                    .formats
                    .iter()
                    .copied()
                    .find(|f| matches!(f, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm))
                    .or_else(|| caps.formats.first().copied())
                    .ok_or_else(|| "surface has no formats".to_string())?;
                let present_mode = if opts.vsync { wgpu::PresentMode::AutoVsync } else { wgpu::PresentMode::AutoNoVsync };
                let alpha_mode = caps.alpha_modes.first().copied().unwrap_or(wgpu::CompositeAlphaMode::Auto);
                let config = wgpu::SurfaceConfiguration {
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                    format: pick,
                    color_space: Default::default(),
                    width,
                    height,
                    present_mode,
                    desired_maximum_frame_latency: 2,
                    alpha_mode,
                    view_formats: vec![],
                };
                surface.configure(&device, &config);
                (Output::Surface { surface, config }, pick)
            }
            None => (Output::Offscreen, CAPTURE_FMT),
        };
        let out_encode = !out_format.has_srgb_suffix();

        let layouts = Self::make_layouts(&device);
        let pc = PipeCtx { device: &device, hdr: hdr_format, samples };
        let pipes = Self::make_pipes(&pc, &layouts, out_format);

        let linear_clamp = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("linear_clamp"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        let shadow_samp = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow_samp"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let ss = opts.shadow_size.clamp(256, 4096);
        let shadow_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("shadow_map"),
            size: wgpu::Extent3d { width: ss, height: ss, depth_or_array_layers: CASCADES as u32 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: Some(wgpu::TextureViewDimension::D2Array),
        });
        let shadow_layers: Vec<wgpu::TextureView> = (0..CASCADES as u32)
            .map(|i| {
                shadow_tex.create_view(&wgpu::TextureViewDescriptor {
                    label: Some("shadow_layer"),
                    dimension: Some(wgpu::TextureViewDimension::D2),
                    base_array_layer: i,
                    array_layer_count: Some(1),
                    ..Default::default()
                })
            })
            .collect();
        let shadow_array = shadow_tex.create_view(&wgpu::TextureViewDescriptor {
            label: Some("shadow_array"),
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });

        let globals_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("globals"),
            size: std::mem::size_of::<prep::GlobalsRaw>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let cascade_bufs: Vec<wgpu::Buffer> = (0..CASCADES)
            .map(|_| {
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("cascade"),
                    size: std::mem::size_of::<prep::CascadeRaw>() as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                })
            })
            .collect();
        let lite_bgs: Vec<wgpu::BindGroup> = cascade_bufs
            .iter()
            .map(|cb| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("lite"),
                    layout: &layouts.lite,
                    entries: &[
                        wgpu::BindGroupEntry { binding: 0, resource: globals_buf.as_entire_binding() },
                        wgpu::BindGroupEntry { binding: 1, resource: cb.as_entire_binding() },
                    ],
                })
            })
            .collect();
        let mk_small = |label: &str| {
            device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: 16, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
        };
        let bloom_params = mk_small("bloom_params");
        let bloom_up_params = mk_small("bloom_up_params");
        let post_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("post"),
            size: std::mem::size_of::<PostRaw>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let targets = Self::make_targets(
            &device,
            &layouts,
            hdr_format,
            samples,
            width,
            height,
            matches!(out, Output::Offscreen),
            &globals_buf,
            &shadow_array,
            &shadow_samp,
            &linear_clamp,
            &bloom_params,
            &bloom_up_params,
            &post_buf,
        );
        let inst_buf = DynBuf::new(&device, "instances", wgpu::BufferUsages::VERTEX, 96 * 4096);
        let part_buf = DynBuf::new(&device, "particles", wgpu::BufferUsages::VERTEX, 64 * 4096);
        let font = crate::hud::Font::builtin();
        let atlas = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("font_atlas"),
            size: wgpu::Extent3d { width: font.atlas_w, height: font.atlas_h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: &atlas, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            &font.pixels,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(font.atlas_w), rows_per_image: Some(font.atlas_h) },
            wgpu::Extent3d { width: font.atlas_w, height: font.atlas_h, depth_or_array_layers: 1 },
        );
        let atlas_view = view(&atlas);
        let hud_u_out = mk_small("hud_out");
        let hud_u_cap = mk_small("hud_capture");
        let hud_bg = |buf: &wgpu::Buffer| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("hud"),
                layout: &layouts.hud,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: buf.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&atlas_view) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&linear_clamp) },
                ],
            })
        };
        let hud_bg_out = hud_bg(&hud_u_out);
        let hud_bg_cap = hud_bg(&hud_u_cap);
        let hud_buf = DynBuf::new(&device, "hud", wgpu::BufferUsages::VERTEX, 80 * 6 * 512);
        let profiler = if device.features().contains(wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS) {
            let n = 16u32;
            let set = device.create_query_set(&wgpu::QuerySetDescriptor { label: Some("ts"), ty: wgpu::QueryType::Timestamp, count: n });
            let resolve = device.create_buffer(&wgpu::BufferDescriptor { label: Some("ts_resolve"), size: 8 * n as u64, usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
            let read = device.create_buffer(&wgpu::BufferDescriptor { label: Some("ts_read"), size: 8 * n as u64, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
            Some(Profiler { set, resolve, read, names: Vec::new(), period: queue.get_timestamp_period(), pending: false })
        } else {
            None
        };

        let mut gpu = Gpu {
            opts,
            device,
            queue,
            info,
            out,
            out_format,
            out_encode,
            hdr_format,
            samples,
            width,
            height,
            layouts,
            pipes,
            linear_clamp,
            shadow_samp,
            shadow_tex,
            shadow_layers,
            shadow_array,
            globals_buf,
            cascade_bufs,
            lite_bgs,
            bloom_params,
            bloom_up_params,
            post_buf,
            targets,
            meshes: HashMap::new(),
            bounds: HashMap::new(),
            inst_buf,
            part_buf,
            profiler,
            last_post: PostRaw::zeroed(),
            ao_cleared: false,
            font,
            hud_u_out,
            hud_u_cap,
            hud_bg_out,
            hud_bg_cap,
            hud_buf,
            hud_count: 0,
        };
        gpu.upload_mesh_internal(builtin::MESH_CUBE, &builtin::cube());
        gpu.upload_mesh_internal(builtin::MESH_SHARD, &builtin::shard());
        gpu.upload_mesh_internal(prep::MESH_WATER_GRID, &builtin::water_grid());
        Ok(gpu)
    }

    pub async fn new_offscreen(width: u32, height: u32, opts: RenderOptions) -> Result<Gpu, String> {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
        if let Some(b) = opts.backends {
            desc.backends = b;
        }
        let instance = wgpu::Instance::new(desc);
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, force_fallback_adapter: false, compatible_surface: None, apply_limit_buckets: false })
            .await
            .map_err(|e| format!("no GPU adapter: {e}"))?;
        Self::from_adapter(adapter, None, width, height, opts).await
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub async fn new_window<W>(window: W, width: u32, height: u32, opts: RenderOptions) -> Result<Gpu, String>
    where
        W: wgpu::WindowHandle + wgpu::rwh::HasDisplayHandle + std::fmt::Debug + Clone + Send + Sync + 'static,
    {
        let mut desc = wgpu::InstanceDescriptor::new_with_display_handle_from_env(Box::new(window.clone()));
        if let Some(b) = opts.backends {
            desc.backends = b;
        }
        let instance = wgpu::Instance::new(desc);
        let surface = instance.create_surface(window).map_err(|e| format!("create_surface failed: {e}"))?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, force_fallback_adapter: false, compatible_surface: Some(&surface), apply_limit_buckets: false })
            .await
            .map_err(|e| format!("no GPU adapter for window: {e}"))?;
        Self::from_adapter(adapter, Some(surface), width, height, opts).await
    }

    #[cfg(target_arch = "wasm32")]
    pub async fn new_canvas(canvas: web_sys::HtmlCanvasElement, width: u32, height: u32, opts: RenderOptions) -> Result<Gpu, String> {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = opts.backends.unwrap_or(wgpu::Backends::BROWSER_WEBGPU | wgpu::Backends::GL);
        let instance = wgpu::util::new_instance_with_webgpu_detection(desc).await;
        let surface = instance.create_surface(wgpu::SurfaceTarget::Canvas(canvas)).map_err(|e| format!("create_surface failed: {e}"))?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, force_fallback_adapter: false, compatible_surface: Some(&surface), apply_limit_buckets: false })
            .await
            .map_err(|e| format!("no GPU adapter for canvas: {e}"))?;
        Self::from_adapter(adapter, Some(surface), width, height, opts).await
    }

    pub fn wait_idle(&self) {
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
    }

    pub fn measure_text(&self, text: &str, size: f32) -> [f32; 2] {
        self.font.measure(text, size)
    }

    pub fn backend_name(&self) -> String {
        format!("{:?} {} (hdr {:?}, msaa {}, out {:?})", self.info.backend, self.info.name, self.hdr_format, self.samples, self.out_format)
    }

    pub fn set_options(&mut self, opts: RenderOptions) {
        let rebuild = opts.msaa != self.opts.msaa;
        self.opts = opts;
        if rebuild {
            let samples = if self.opts.msaa >= 4 { 4 } else { 1 };
            self.samples = samples;
            let pc = PipeCtx { device: &self.device, hdr: self.hdr_format, samples };
            self.pipes = Self::make_pipes(&pc, &self.layouts, self.out_format);
            self.rebuild_targets();
        }
    }

    fn make_layouts(device: &wgpu::Device) -> Layouts {
        let vf = wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT;
        let f = wgpu::ShaderStages::FRAGMENT;
        let lite = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("lite"),
            entries: &[bgl_entry(0, vf, uniform_ty()), bgl_entry(1, wgpu::ShaderStages::VERTEX, uniform_ty())],
        });
        let full = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("full"),
            entries: &[
                bgl_entry(0, vf, uniform_ty()),
                bgl_entry(1, f, depth_ty(wgpu::TextureViewDimension::D2Array)),
                bgl_entry(2, f, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison)),
                bgl_entry(3, f, tex_ty(true)),
                bgl_entry(4, f, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
                bgl_entry(5, f, tex_ty(false)),
                bgl_entry(6, f, tex_ty(true)),
            ],
        });
        let ssao = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ssao"),
            entries: &[
                bgl_entry(0, f, uniform_ty()),
                bgl_entry(1, f, tex_ty(false)),
                bgl_entry(2, f, tex_ty(false)),
                bgl_entry(3, f, tex_ty(false)),
            ],
        });
        let bloom = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("bloom"),
            entries: &[
                bgl_entry(0, f, tex_ty(true)),
                bgl_entry(1, f, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
                bgl_entry(2, f, uniform_ty()),
            ],
        });
        let post = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("post"),
            entries: &[
                bgl_entry(0, f, uniform_ty()),
                bgl_entry(1, f, tex_ty(true)),
                bgl_entry(2, f, tex_ty(true)),
                bgl_entry(3, f, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
            ],
        });
        let hud = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("hud"),
            entries: &[
                bgl_entry(0, vf, uniform_ty()),
                bgl_entry(1, f, tex_ty(true)),
                bgl_entry(2, f, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
            ],
        });
        Layouts { lite, full, ssao, bloom, post, hud }
    }

    fn make_pipes(pc: &PipeCtx, l: &Layouts, out_format: wgpu::TextureFormat) -> Pipes {
        let device = pc.device;
        let (va, ia, na) = vertex_layouts();
        let vbl = wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<Vertex>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &va };
        let ibl = wgpu::VertexBufferLayout { array_stride: INST_STRIDE, step_mode: wgpu::VertexStepMode::Instance, attributes: &ia };
        let nbl = wgpu::VertexBufferLayout { array_stride: 12, step_mode: wgpu::VertexStepMode::Vertex, attributes: &na };
        let mesh_bufs = [Some(vbl.clone()), Some(ibl.clone())];
        let outline_bufs = [Some(vbl.clone()), Some(ibl.clone()), Some(nbl)];

        let depth_mod = shader(device, "depth", &[COMMON, DEPTH_SRC]);
        let mesh_mod = shader(device, "mesh", &[COMMON, BINDINGS, MESH_SRC]);
        let sky_mod = shader(device, "sky", &[COMMON, BINDINGS, SKY_SRC]);
        let part_mod = shader(device, "particles", &[COMMON, BINDINGS, PARTICLES_SRC]);
        let ssao_mod = shader(device, "ssao", &[COMMON, SSAO_SRC]);
        let bloom_mod = shader(device, "bloom", &[BLOOM_SRC]);
        let post_mod = shader(device, "post", &[POST_SRC]);

        let lay = |label: &str, bgl: &wgpu::BindGroupLayout| device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some(label), bind_group_layouts: &[Some(bgl)], immediate_size: 0 });
        let lite_l = lay("lite", &l.lite);
        let full_l = lay("full", &l.full);
        let ssao_l = lay("ssao", &l.ssao);
        let bloom_l = lay("bloom", &l.bloom);
        let post_l = lay("post", &l.post);

        let co = wgpu::PipelineCompilationOptions::default;
        let prim = |cull: Option<wgpu::Face>| wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleList, front_face: wgpu::FrontFace::Ccw, cull_mode: cull, ..Default::default() };
        let ds = |write: bool, cmp: wgpu::CompareFunction| {
            Some(wgpu::DepthStencilState { format: DEPTH, depth_write_enabled: Some(write), depth_compare: Some(cmp), stencil: Default::default(), bias: Default::default() })
        };
        let ms = |count: u32| wgpu::MultisampleState { count, mask: !0, alpha_to_coverage_enabled: false };
        let premul = Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        let additive = Some(wgpu::BlendState {
            color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add },
            alpha: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add },
        });
        let target = |format: wgpu::TextureFormat, blend: Option<wgpu::BlendState>| [Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })];

        let shadow = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("shadow"),
            layout: Some(&lite_l),
            vertex: wgpu::VertexState { module: &depth_mod, entry_point: Some("vs_shadow"), compilation_options: co(), buffers: &mesh_bufs },
            primitive: prim(None),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: Default::default(),
                bias: wgpu::DepthBiasState { constant: 2, slope_scale: 1.5, clamp: 0.0 },
            }),
            multisample: ms(1),
            fragment: None,
            multiview_mask: None,
            cache: None,
        });
        let prepass = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("prepass"),
            layout: Some(&lite_l),
            vertex: wgpu::VertexState { module: &depth_mod, entry_point: Some("vs_prepass"), compilation_options: co(), buffers: &mesh_bufs },
            primitive: prim(None),
            depth_stencil: ds(true, wgpu::CompareFunction::Greater),
            multisample: ms(1),
            fragment: Some(wgpu::FragmentState { module: &depth_mod, entry_point: Some("fs_prepass"), compilation_options: co(), targets: &target(NORMAL_FMT, None) }),
            multiview_mask: None,
            cache: None,
        });
        let hdr_t = target(pc.hdr, None);
        let hdr_premul = target(pc.hdr, premul);
        let mesh_pipe = |label: &str, fs: &str, targets: &[Option<wgpu::ColorTargetState>], depth: Option<wgpu::DepthStencilState>, cull: Option<wgpu::Face>| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&full_l),
                vertex: wgpu::VertexState { module: &mesh_mod, entry_point: Some(if fs == "fs_water" { "vs_water" } else { "vs_main" }), compilation_options: co(), buffers: &mesh_bufs },
                primitive: prim(cull),
                depth_stencil: depth,
                multisample: ms(pc.samples),
                fragment: Some(wgpu::FragmentState { module: &mesh_mod, entry_point: Some(fs), compilation_options: co(), targets }),
                multiview_mask: None,
                cache: None,
            })
        };
        let main = mesh_pipe("main", "fs_main", &hdr_t, ds(true, wgpu::CompareFunction::Greater), None);
        let trans = mesh_pipe("trans", "fs_trans", &hdr_premul, ds(false, wgpu::CompareFunction::Greater), None);
        let water = mesh_pipe("water", "fs_water", &hdr_premul, ds(false, wgpu::CompareFunction::Greater), None);
        let glass = mesh_pipe("glass", "fs_glass", &hdr_t, ds(true, wgpu::CompareFunction::Greater), None);
        let outline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("outline"),
            layout: Some(&full_l),
            vertex: wgpu::VertexState { module: &mesh_mod, entry_point: Some("vs_outline"), compilation_options: co(), buffers: &outline_bufs },
            primitive: prim(Some(wgpu::Face::Front)),
            depth_stencil: ds(true, wgpu::CompareFunction::Greater),
            multisample: ms(pc.samples),
            fragment: Some(wgpu::FragmentState { module: &mesh_mod, entry_point: Some("fs_outline"), compilation_options: co(), targets: &hdr_t }),
            multiview_mask: None,
            cache: None,
        });
        let sky = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("sky"),
            layout: Some(&full_l),
            vertex: wgpu::VertexState { module: &sky_mod, entry_point: Some("vs_sky"), compilation_options: co(), buffers: &[] },
            primitive: prim(None),
            depth_stencil: ds(false, wgpu::CompareFunction::GreaterEqual),
            multisample: ms(pc.samples),
            fragment: Some(wgpu::FragmentState { module: &sky_mod, entry_point: Some("fs_sky"), compilation_options: co(), targets: &hdr_t }),
            multiview_mask: None,
            cache: None,
        });
        let pa = [
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 0, shader_location: 0 },
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 16, shader_location: 1 },
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 32, shader_location: 2 },
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 48, shader_location: 3 },
        ];
        let part_bufs = [Some(wgpu::VertexBufferLayout { array_stride: PART_STRIDE, step_mode: wgpu::VertexStepMode::Instance, attributes: &pa })];
        let particles = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("particles"),
            layout: Some(&full_l),
            vertex: wgpu::VertexState { module: &part_mod, entry_point: Some("vs_particle"), compilation_options: co(), buffers: &part_bufs },
            primitive: prim(None),
            depth_stencil: ds(false, wgpu::CompareFunction::Greater),
            multisample: ms(pc.samples),
            fragment: Some(wgpu::FragmentState { module: &part_mod, entry_point: Some("fs_particle"), compilation_options: co(), targets: &hdr_premul }),
            multiview_mask: None,
            cache: None,
        });
        let full_pipe = |label: &str, module: &wgpu::ShaderModule, layout: &wgpu::PipelineLayout, fs: &str, format: wgpu::TextureFormat, blend: Option<wgpu::BlendState>| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(layout),
                vertex: wgpu::VertexState { module, entry_point: Some("vs_full"), compilation_options: co(), buffers: &[] },
                primitive: prim(None),
                depth_stencil: None,
                multisample: ms(1),
                fragment: Some(wgpu::FragmentState { module, entry_point: Some(fs), compilation_options: co(), targets: &target(format, blend) }),
                multiview_mask: None,
                cache: None,
            })
        };
        let ssao = full_pipe("ssao", &ssao_mod, &ssao_l, "fs_ssao", AO_FMT, None);
        let blur = full_pipe("ssao_blur", &ssao_mod, &ssao_l, "fs_blur", AO_FMT, None);
        let bloom_first = full_pipe("bloom_first", &bloom_mod, &bloom_l, "fs_down_first", pc.hdr, None);
        let bloom_down = full_pipe("bloom_down", &bloom_mod, &bloom_l, "fs_down", pc.hdr, None);
        let bloom_up = full_pipe("bloom_up", &bloom_mod, &bloom_l, "fs_up", pc.hdr, additive);
        let post_out = full_pipe("post_out", &post_mod, &post_l, "fs_post", out_format, None);
        let post_capture = full_pipe("post_capture", &post_mod, &post_l, "fs_post", CAPTURE_FMT, None);
        let hud_mod = shader(device, "hud", &[HUD_SRC]);
        let hud_l = lay("hud", &l.hud);
        let ha = [
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 0, shader_location: 0 },
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 8, shader_location: 1 },
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 16, shader_location: 2 },
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 32, shader_location: 3 },
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 48, shader_location: 4 },
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 64, shader_location: 5 },
        ];
        let hud_bufs = [Some(wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<crate::hud::HudVert>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &ha })];
        let hud_pipe = |label: &str, format: wgpu::TextureFormat| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&hud_l),
                vertex: wgpu::VertexState { module: &hud_mod, entry_point: Some("vs_hud"), compilation_options: co(), buffers: &hud_bufs },
                primitive: prim(None),
                depth_stencil: None,
                multisample: ms(1),
                fragment: Some(wgpu::FragmentState { module: &hud_mod, entry_point: Some("fs_hud"), compilation_options: co(), targets: &target(format, premul) }),
                multiview_mask: None,
                cache: None,
            })
        };
        let hud_out = hud_pipe("hud_out", out_format);
        let hud_capture = hud_pipe("hud_capture", CAPTURE_FMT);
        Pipes { shadow, prepass, main, trans, outline, water, sky, particles, ssao, blur, bloom_first, bloom_down, bloom_up, post_out, post_capture, hud_out, hud_capture, glass }
    }

    #[allow(clippy::too_many_arguments)]
    fn make_targets(
        device: &wgpu::Device,
        l: &Layouts,
        hdr_format: wgpu::TextureFormat,
        samples: u32,
        w: u32,
        h: u32,
        offscreen: bool,
        globals: &wgpu::Buffer,
        shadow_array: &wgpu::TextureView,
        shadow_samp: &wgpu::Sampler,
        linear: &wgpu::Sampler,
        bloom_params: &wgpu::Buffer,
        bloom_up_params: &wgpu::Buffer,
        post_buf: &wgpu::Buffer,
    ) -> Targets {
        let ra = wgpu::TextureUsages::RENDER_ATTACHMENT;
        let tb = wgpu::TextureUsages::TEXTURE_BINDING;
        let msaa_color = if samples > 1 { Some(view(&tex(device, "msaa_color", w, h, hdr_format, samples, ra))) } else { None };
        let hdr_tex = tex(device, "hdr", w, h, hdr_format, 1, ra | tb | wgpu::TextureUsages::COPY_SRC);
        let hdr = view(&hdr_tex);
        let scene_copy = tex(device, "scene_copy", w, h, hdr_format, 1, tb | wgpu::TextureUsages::COPY_DST);
        let scene_view = view(&scene_copy);
        let depth = view(&tex(device, "depth", w, h, DEPTH, samples, ra));
        let pre_depth = view(&tex(device, "pre_depth", w, h, DEPTH, 1, ra | tb));
        let pre_normal = view(&tex(device, "pre_normal", w, h, NORMAL_FMT, 1, ra | tb));
        let aw = (w / 2).max(1);
        let ah = (h / 2).max(1);
        let ao_raw = view(&tex(device, "ao_raw", aw, ah, AO_FMT, 1, ra | tb));
        let ao = view(&tex(device, "ao", aw, ah, AO_FMT, 1, ra | tb));
        let mut bloom = Vec::new();
        let mut bloom_sizes = Vec::new();
        let (mut bw, mut bh) = ((w / 2).max(1), (h / 2).max(1));
        for _ in 0..BLOOM_LEVELS {
            bloom.push(view(&tex(device, "bloom", bw, bh, hdr_format, 1, ra | tb)));
            bloom_sizes.push((bw, bh));
            bw = (bw / 2).max(1);
            bh = (bh / 2).max(1);
        }
        let output = if offscreen {
            let t = tex(device, "output", w, h, CAPTURE_FMT, 1, ra | wgpu::TextureUsages::COPY_SRC);
            let v = view(&t);
            Some((t, v))
        } else {
            None
        };
        let full_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("full"),
            layout: &l.full,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: globals.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(shadow_array) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(shadow_samp) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&ao) },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::Sampler(linear) },
                wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::TextureView(&pre_depth) },
                wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::TextureView(&scene_view) },
            ],
        });
        let ssao_bg_for = |ao_in: &wgpu::TextureView| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("ssao"),
                layout: &l.ssao,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: globals.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&pre_depth) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&pre_normal) },
                    wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(ao_in) },
                ],
            })
        };
        let ssao_bg = ssao_bg_for(&ao);
        let blur_bg = ssao_bg_for(&ao_raw);
        let bloom_bg = |src: &wgpu::TextureView, params: &wgpu::Buffer| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("bloom"),
                layout: &l.bloom,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(src) },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(linear) },
                    wgpu::BindGroupEntry { binding: 2, resource: params.as_entire_binding() },
                ],
            })
        };
        let mut bloom_down_bgs = vec![bloom_bg(&hdr, bloom_params)];
        for i in 0..BLOOM_LEVELS - 1 {
            bloom_down_bgs.push(bloom_bg(&bloom[i], bloom_params));
        }
        let mut bloom_up_bgs = Vec::new();
        for i in (1..BLOOM_LEVELS).rev() {
            bloom_up_bgs.push(bloom_bg(&bloom[i], bloom_up_params));
        }
        let post_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("post"),
            layout: &l.post,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: post_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&hdr) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&bloom[0]) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(linear) },
            ],
        });
        Targets { msaa_color, hdr, hdr_tex, scene_copy, depth, pre_depth, pre_normal, ao_raw, ao, bloom, bloom_sizes, output, full_bg, ssao_bg, blur_bg, bloom_down_bgs, bloom_up_bgs, post_bg }
    }

    fn rebuild_targets(&mut self) {
        self.targets = Self::make_targets(
            &self.device,
            &self.layouts,
            self.hdr_format,
            self.samples,
            self.width,
            self.height,
            matches!(self.out, Output::Offscreen),
            &self.globals_buf,
            &self.shadow_array,
            &self.shadow_samp,
            &self.linear_clamp,
            &self.bloom_params,
            &self.bloom_up_params,
            &self.post_buf,
        );
        self.ao_cleared = false;
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        self.width = w;
        self.height = h;
        if let Output::Surface { surface, config } = &mut self.out {
            config.width = w;
            config.height = h;
            surface.configure(&self.device, config);
        }
        self.rebuild_targets();
    }

    fn upload_mesh_internal(&mut self, id: MeshId, mesh: &MeshData) {
        if mesh.vertices.is_empty() || mesh.indices.is_empty() {
            self.meshes.remove(&id);
            self.bounds.remove(&id);
            return;
        }
        let mk = |label: &str, data: &[u8], usage: wgpu::BufferUsages| {
            let size = (data.len() as u64).div_ceil(4) * 4;
            let buf = self.device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: size.max(4), usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
            let mut padded = data.to_vec();
            padded.resize(size as usize, 0);
            self.queue.write_buffer(&buf, 0, &padded);
            buf
        };
        let vbuf = mk("mesh_v", bytemuck::cast_slice(&mesh.vertices), wgpu::BufferUsages::VERTEX);
        let ibuf = mk("mesh_i", bytemuck::cast_slice(&mesh.indices), wgpu::BufferUsages::INDEX);
        let smooth = smooth_normals(&mesh.vertices);
        let nbuf = mk("mesh_n", bytemuck::cast_slice(&smooth), wgpu::BufferUsages::VERTEX);
        let (lo, hi) = mesh.bounds();
        let lo = Vec3::from(lo);
        let hi = Vec3::from(hi);
        let center = (lo + hi) * 0.5;
        let radius = mesh.vertices.iter().map(|v| (Vec3::from(v.pos) - center).length()).fold(0.0f32, f32::max);
        let b = MeshBounds { center, radius: radius.max(1e-3) };
        self.meshes.insert(id, GpuMesh { vbuf, ibuf, nbuf, index_count: mesh.indices.len() as u32, bounds: b });
        self.bounds.insert(id, b);
    }

    pub fn upload_mesh(&mut self, id: MeshId, mesh: &MeshData) {
        self.upload_mesh_internal(id, mesh);
    }

    pub fn remove_mesh(&mut self, id: MeshId) {
        self.meshes.remove(&id);
        self.bounds.remove(&id);
    }

    pub fn has_mesh(&self, id: MeshId) -> bool {
        self.meshes.contains_key(&id)
    }

    fn post_raw(&self, frame: &Frame, encode: bool) -> PostRaw {
        let env = &frame.env;
        let tm = match self.opts.tonemap {
            Tonemap::AgX => 0.0,
            Tonemap::Neutral => 1.0,
            Tonemap::Aces => 2.0,
        };
        let bloom = if self.opts.bloom { env.bloom.max(0.0) * 0.12 } else { 0.0 };
        PostRaw {
            fade: frame.fade,
            grade: [env.exposure.max(0.0), env.saturation.max(0.0), env.contrast.max(0.1), env.vignette.clamp(0.0, 1.0)],
            opts: [if encode { 1.0 } else { 0.0 }, bloom, tm, 0.0],
            extra: [self.opts.warmth, 1.25, 1.2, self.width as f32 / self.height.max(1) as f32],
        }
    }

    fn draw_late(pass: &mut wgpu::RenderPass<'_>, pipes: &Pipes, meshes: &HashMap<MeshId, GpuMesh>, inst: &wgpu::Buffer, part: &wgpu::Buffer, p: &Prepared, draws: &mut u32) {
        if !p.trans.is_empty() {
            pass.set_pipeline(&pipes.trans);
            Self::draw_batches(pass, meshes, inst, &p.trans, false, draws);
        }
        if !p.particles.is_empty() {
            let n = p.particles.len() as u64;
            pass.set_pipeline(&pipes.particles);
            pass.set_vertex_buffer(0, part.slice(0..n * PART_STRIDE));
            pass.draw(0..6, 0..n as u32);
            *draws += 1;
        }
    }

    fn draw_batches(pass: &mut wgpu::RenderPass<'_>, meshes: &HashMap<MeshId, GpuMesh>, inst: &wgpu::Buffer, batches: &[Batch], with_smooth: bool, stats: &mut u32) {
        for b in batches {
            let Some(m) = meshes.get(&b.mesh) else { continue };
            pass.set_vertex_buffer(0, m.vbuf.slice(..));
            pass.set_vertex_buffer(1, inst.slice(b.first as u64 * INST_STRIDE..(b.first + b.count) as u64 * INST_STRIDE));
            if with_smooth {
                pass.set_vertex_buffer(2, m.nbuf.slice(..));
            }
            pass.set_index_buffer(m.ibuf.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..m.index_count, 0, 0..b.count);
            *stats += 1;
        }
    }

    fn ts(&mut self, enc: &mut wgpu::CommandEncoder, name: &'static str) {
        if let Some(p) = &mut self.profiler {
            let i = p.names.len() as u32;
            if i < 16 {
                enc.write_timestamp(&p.set, i);
                p.names.push(name);
            }
        }
    }

    pub fn render(&mut self, frame: &Frame) -> FrameStats {
        let settings = PrepSettings { width: self.width, height: self.height, shadow_size: self.opts.shadow_size.clamp(256, 4096), ssao: self.opts.ssao && frame.env.ao > 0.0 };
        let p: Prepared = prep::prepare(frame, &self.bounds, &settings);
        let mut stats = FrameStats { visible: p.visible, culled: p.culled, particles: p.particles.len() as u32, instances_uploaded: p.instances.len() as u32, ..Default::default() };
        self.queue.write_buffer(&self.globals_buf, 0, bytemuck::bytes_of(&p.globals));
        for (i, c) in p.cascades.iter().enumerate() {
            self.queue.write_buffer(&self.cascade_bufs[i], 0, bytemuck::bytes_of(c));
        }
        self.inst_buf.write(&self.device, &self.queue, bytemuck::cast_slice(&p.instances));
        self.part_buf.write(&self.device, &self.queue, bytemuck::cast_slice(&p.particles));
        let thr = frame.env.bloom_threshold.max(0.0);
        self.queue.write_buffer(&self.bloom_params, 0, bytemuck::cast_slice(&[thr, 1.0, 1.0, 0.0f32]));
        self.queue.write_buffer(&self.bloom_up_params, 0, bytemuck::cast_slice(&[thr, 1.0, 1.0, 0.0f32]));
        let post = self.post_raw(frame, self.out_encode);
        self.last_post = self.post_raw(frame, true);
        self.queue.write_buffer(&self.post_buf, 0, bytemuck::bytes_of(&post));

        let surface_tex = match &self.out {
            Output::Surface { surface, config } => match surface.get_current_texture() {
                wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => Some(t),
                wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                    surface.configure(&self.device, config);
                    return stats;
                }
                _ => return stats,
            },
            Output::Offscreen => None,
        };

        let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("frame") });
        if let Some(pr) = &mut self.profiler {
            pr.names.clear();
        }
        self.ts(&mut enc, "start");

        for ci in 0..CASCADES {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shadow"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.shadow_layers[ci],
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            if ci < p.cascade_count {
                pass.set_pipeline(&self.pipes.shadow);
                pass.set_bind_group(0, &self.lite_bgs[ci], &[]);
                Self::draw_batches(&mut pass, &self.meshes, &self.inst_buf.buf, &p.shadow[ci], false, &mut stats.shadow_draws);
            }
        }
        self.ts(&mut enc, "shadows");

        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("prepass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.targets.pre_normal,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.5, g: 0.5, b: 1.0, a: 0.0 }), store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.targets.pre_depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.pipes.prepass);
            pass.set_bind_group(0, &self.lite_bgs[0], &[]);
            Self::draw_batches(&mut pass, &self.meshes, &self.inst_buf.buf, &p.opaque, false, &mut stats.draw_calls);
        }
        self.ts(&mut enc, "prepass");

        if settings.ssao {
            {
                let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("ssao"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &self.targets.ao_raw,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::WHITE), store: wgpu::StoreOp::Store },
                    })],
                    ..Default::default()
                });
                pass.set_pipeline(&self.pipes.ssao);
                pass.set_bind_group(0, &self.targets.ssao_bg, &[]);
                pass.draw(0..3, 0..1);
            }
            {
                let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("ssao_blur"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &self.targets.ao,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::WHITE), store: wgpu::StoreOp::Store },
                    })],
                    ..Default::default()
                });
                pass.set_pipeline(&self.pipes.blur);
                pass.set_bind_group(0, &self.targets.blur_bg, &[]);
                pass.draw(0..3, 0..1);
            }
            self.ao_cleared = false;
        } else if !self.ao_cleared {
            let _pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ao_clear"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.targets.ao,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::WHITE), store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            self.ao_cleared = true;
        }
        self.ts(&mut enc, "ssao");

        {
            let split = !p.glass.is_empty();
            let (view, resolve, store) = match &self.targets.msaa_color {
                Some(m) => (m, Some(&self.targets.hdr), if split { wgpu::StoreOp::Store } else { wgpu::StoreOp::Discard }),
                None => (&self.targets.hdr, None, wgpu::StoreOp::Store),
            };
            let depth_store = if split { wgpu::StoreOp::Store } else { wgpu::StoreOp::Discard };
            {
                let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("main"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view,
                        depth_slice: None,
                        resolve_target: resolve,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &self.targets.depth,
                        depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: depth_store }),
                        stencil_ops: None,
                    }),
                    ..Default::default()
                });
                pass.set_bind_group(0, &self.targets.full_bg, &[]);
                pass.set_pipeline(&self.pipes.main);
                Self::draw_batches(&mut pass, &self.meshes, &self.inst_buf.buf, &p.opaque, false, &mut stats.draw_calls);
                if !p.outline.is_empty() {
                    pass.set_pipeline(&self.pipes.outline);
                    Self::draw_batches(&mut pass, &self.meshes, &self.inst_buf.buf, &p.outline, true, &mut stats.draw_calls);
                }
                pass.set_pipeline(&self.pipes.sky);
                pass.draw(0..3, 0..1);
                if !p.water.is_empty() {
                    pass.set_pipeline(&self.pipes.water);
                    Self::draw_batches(&mut pass, &self.meshes, &self.inst_buf.buf, &p.water, false, &mut stats.draw_calls);
                }
                if !split {
                    Self::draw_late(&mut pass, &self.pipes, &self.meshes, &self.inst_buf.buf, &self.part_buf.buf, &p, &mut stats.draw_calls);
                }
            }
            if split {
                let size = self.targets.hdr_tex.size();
                enc.copy_texture_to_texture(self.targets.hdr_tex.as_image_copy(), self.targets.scene_copy.as_image_copy(), size);
                let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("glass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view,
                        depth_slice: None,
                        resolve_target: resolve,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: if resolve.is_some() { wgpu::StoreOp::Discard } else { wgpu::StoreOp::Store } },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &self.targets.depth,
                        depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Discard }),
                        stencil_ops: None,
                    }),
                    ..Default::default()
                });
                pass.set_bind_group(0, &self.targets.full_bg, &[]);
                pass.set_pipeline(&self.pipes.glass);
                Self::draw_batches(&mut pass, &self.meshes, &self.inst_buf.buf, &p.glass, false, &mut stats.draw_calls);
                Self::draw_late(&mut pass, &self.pipes, &self.meshes, &self.inst_buf.buf, &self.part_buf.buf, &p, &mut stats.draw_calls);
            }
        }
        self.ts(&mut enc, "main");

        if self.opts.bloom && frame.env.bloom > 0.0 {
            for i in 0..BLOOM_LEVELS {
                let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("bloom_down"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &self.targets.bloom[i],
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                    })],
                    ..Default::default()
                });
                pass.set_pipeline(if i == 0 { &self.pipes.bloom_first } else { &self.pipes.bloom_down });
                pass.set_bind_group(0, &self.targets.bloom_down_bgs[i], &[]);
                pass.draw(0..3, 0..1);
            }
            for (k, i) in (0..BLOOM_LEVELS - 1).rev().enumerate() {
                let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("bloom_up"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &self.targets.bloom[i],
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                    })],
                    ..Default::default()
                });
                pass.set_pipeline(&self.pipes.bloom_up);
                pass.set_bind_group(0, &self.targets.bloom_up_bgs[k], &[]);
                pass.draw(0..3, 0..1);
            }
        }
        self.ts(&mut enc, "bloom");

        let surface_view = surface_tex.as_ref().map(|t| t.texture.create_view(&wgpu::TextureViewDescriptor::default()));
        {
            let target = match (&surface_view, &self.targets.output) {
                (Some(v), _) => v,
                (None, Some((_, v))) => v,
                _ => return stats,
            };
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("post"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            pass.set_pipeline(if surface_view.is_some() { &self.pipes.post_out } else { &self.pipes.post_capture });
            pass.set_bind_group(0, &self.targets.post_bg, &[]);
            pass.draw(0..3, 0..1);
        }
        self.ts(&mut enc, "post");
        let verts = crate::hud::build_hud(&self.font, &frame.hud, &frame.camera, self.width, self.height);
        self.hud_count = verts.len() as u32;
        if !verts.is_empty() {
            let (w, h) = (self.width as f32, self.height as f32);
            self.queue.write_buffer(&self.hud_u_out, 0, bytemuck::cast_slice(&[w, h, if self.out_encode { 1.0 } else { 0.0 }, 0.0f32]));
            self.queue.write_buffer(&self.hud_u_cap, 0, bytemuck::cast_slice(&[w, h, 1.0, 0.0f32]));
            self.hud_buf.write(&self.device, &self.queue, bytemuck::cast_slice(&verts));
            let target = match (&surface_view, &self.targets.output) {
                (Some(v), _) => v,
                (None, Some((_, v))) => v,
                _ => return stats,
            };
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("hud"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            pass.set_pipeline(if surface_view.is_some() { &self.pipes.hud_out } else { &self.pipes.hud_capture });
            pass.set_bind_group(0, if surface_view.is_some() { &self.hud_bg_out } else { &self.hud_bg_cap }, &[]);
            pass.set_vertex_buffer(0, self.hud_buf.buf.slice(..));
            pass.draw(0..self.hud_count, 0..1);
            stats.draw_calls += 1;
        }
        self.ts(&mut enc, "hud");

        if let Some(pr) = &mut self.profiler {
            if !pr.pending && !pr.names.is_empty() {
                let n = pr.names.len() as u32;
                enc.resolve_query_set(&pr.set, 0..n, &pr.resolve, 0);
                enc.copy_buffer_to_buffer(&pr.resolve, 0, &pr.read, 0, 8 * n as u64);
                pr.pending = true;
            }
        }
        self.queue.submit(Some(enc.finish()));
        if let Some(t) = surface_tex {
            self.queue.present(t);
        }
        stats
    }

    pub fn read_timings(&mut self) -> Option<GpuTimings> {
        let pr = self.profiler.as_mut()?;
        if !pr.pending {
            return None;
        }
        let n = pr.names.len();
        let slice = pr.read.slice(0..8 * n as u64);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
        let Ok(data) = slice.get_mapped_range() else {
            pr.pending = false;
            return None;
        };
        let vals: Vec<u64> = bytemuck::cast_slice::<u8, u64>(&data).to_vec();
        drop(data);
        pr.read.unmap();
        pr.pending = false;
        let mut out = GpuTimings::default();
        for i in 1..n {
            let ms = (vals[i].wrapping_sub(vals[i - 1])) as f64 * pr.period as f64 / 1.0e6;
            out.passes.push((pr.names[i].to_string(), ms));
        }
        out.total_ms = (vals[n - 1].wrapping_sub(vals[0])) as f64 * pr.period as f64 / 1.0e6;
        Some(out)
    }

    pub fn capture(&mut self) -> Vec<u8> {
        let w = self.width;
        let h = self.height;
        let owned;
        let texture: &wgpu::Texture = match &self.targets.output {
            Some((t, _)) => t,
            None => {
                let t = tex(&self.device, "capture", w, h, CAPTURE_FMT, 1, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
                let v = view(&t);
                self.queue.write_buffer(&self.post_buf, 0, bytemuck::bytes_of(&self.last_post));
                let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("capture_post") });
                {
                    let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("post_capture"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: &v,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                        })],
                        ..Default::default()
                    });
                    pass.set_pipeline(&self.pipes.post_capture);
                    pass.set_bind_group(0, &self.targets.post_bg, &[]);
                    pass.draw(0..3, 0..1);
                    if self.hud_count > 0 {
                        pass.set_pipeline(&self.pipes.hud_capture);
                        pass.set_bind_group(0, &self.hud_bg_cap, &[]);
                        pass.set_vertex_buffer(0, self.hud_buf.buf.slice(..));
                        pass.draw(0..self.hud_count, 0..1);
                    }
                }
                self.queue.submit(Some(enc.finish()));
                owned = t;
                &owned
            }
        };
        read_texture(&self.device, &self.queue, texture, w, h)
    }
}

fn read_texture(device: &wgpu::Device, queue: &wgpu::Queue, texture: &wgpu::Texture, w: u32, h: u32) -> Vec<u8> {
    let row = w * 4;
    let padded = row.div_ceil(256) * 256;
    let buf = device.create_buffer(&wgpu::BufferDescriptor { label: Some("readback"), size: (padded * h) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("readback") });
    enc.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo { texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(padded), rows_per_image: Some(h) } },
        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
    queue.submit(Some(enc.finish()));
    let slice = buf.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let data = slice.get_mapped_range().expect("map readback");
    let mut out = Vec::with_capacity((row * h) as usize);
    for y in 0..h {
        let s = (y * padded) as usize;
        out.extend_from_slice(&data[s..s + row as usize]);
    }
    drop(data);
    buf.unmap();
    out
}

fn smooth_normals(verts: &[Vertex]) -> Vec<[f32; 3]> {
    let key = |p: [f32; 3]| ((p[0] * 512.0).round() as i32, (p[1] * 512.0).round() as i32, (p[2] * 512.0).round() as i32);
    let mut acc: HashMap<(i32, i32, i32), Vec3> = HashMap::new();
    for v in verts {
        let e = acc.entry(key(v.pos)).or_insert(Vec3::ZERO);
        *e += Vec3::from(v.normal);
    }
    verts
        .iter()
        .map(|v| {
            let n = acc.get(&key(v.pos)).copied().unwrap_or(Vec3::Y);
            n.normalize_or(Vec3::from(v.normal)).to_array()
        })
        .collect()
}
