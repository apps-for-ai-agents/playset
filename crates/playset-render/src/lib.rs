mod builtin;
mod gpu;
mod hud;
pub use hud::bottom_band;
mod prep;

pub use prep::{MESH_CUBE, MESH_SHARD};
pub use gpu::{shader_modules, GpuTimings, RenderOptions, Tonemap};
pub use wgpu;

use playset_scene::{Frame, MeshData, MeshId};

#[derive(Clone, Debug, Default)]
pub struct FrameStats {
    pub visible: u32,
    pub culled: u32,
    pub draw_calls: u32,
    pub shadow_draws: u32,
    pub particles: u32,
    pub instances_uploaded: u32,
}

pub struct Renderer {
    pub width: u32,
    pub height: u32,
    pub stats: FrameStats,
    inner: gpu::Gpu,
}

impl Renderer {
    pub async fn new_offscreen(width: u32, height: u32) -> Result<Renderer, String> {
        Self::new_offscreen_with(width, height, RenderOptions::default()).await
    }

    pub async fn new_offscreen_with(width: u32, height: u32, opts: RenderOptions) -> Result<Renderer, String> {
        let inner = gpu::Gpu::new_offscreen(width.max(1), height.max(1), opts).await?;
        Ok(Renderer { width: width.max(1), height: height.max(1), stats: FrameStats::default(), inner })
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn new_offscreen_blocking(width: u32, height: u32, opts: RenderOptions) -> Result<Renderer, String> {
        pollster::block_on(Self::new_offscreen_with(width, height, opts))
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub async fn new_window<W>(window: W, width: u32, height: u32, opts: RenderOptions) -> Result<Renderer, String>
    where
        W: wgpu::WindowHandle + wgpu::rwh::HasDisplayHandle + std::fmt::Debug + Clone + Send + Sync + 'static,
    {
        let inner = gpu::Gpu::new_window(window, width.max(1), height.max(1), opts).await?;
        Ok(Renderer { width: width.max(1), height: height.max(1), stats: FrameStats::default(), inner })
    }

    #[cfg(target_arch = "wasm32")]
    pub async fn new_canvas(canvas: web_sys::HtmlCanvasElement, opts: RenderOptions) -> Result<Renderer, String> {
        let width = canvas.width().max(1);
        let height = canvas.height().max(1);
        let inner = gpu::Gpu::new_canvas(canvas, width, height, opts).await?;
        Ok(Renderer { width, height, stats: FrameStats::default(), inner })
    }

    pub fn wait_idle(&self) {
        self.inner.wait_idle();
    }

    pub fn hud_scale(&self) -> f32 {
        hud::hud_scale(self.width as f32, self.height as f32)
    }

    pub fn measure_text(&self, text: &str, size_px_at_1080: f32) -> [f32; 2] {
        self.inner.measure_text(text, size_px_at_1080)
    }

    pub fn backend_name(&self) -> String {
        self.inner.backend_name()
    }

    pub fn options(&self) -> &RenderOptions {
        &self.inner.opts
    }

    pub fn set_options(&mut self, opts: RenderOptions) {
        self.inner.set_options(opts);
    }

    pub fn upload_mesh(&mut self, id: MeshId, mesh: &MeshData) {
        self.inner.upload_mesh(id, mesh);
    }

    pub fn remove_mesh(&mut self, id: MeshId) {
        self.inner.remove_mesh(id);
    }

    pub fn has_mesh(&self, id: MeshId) -> bool {
        self.inner.has_mesh(id)
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        let w = width.max(1);
        let h = height.max(1);
        if w == self.width && h == self.height {
            return;
        }
        self.width = w;
        self.height = h;
        self.inner.resize(w, h);
    }

    pub fn render(&mut self, frame: &Frame) {
        self.stats = self.inner.render(frame);
    }

    pub fn capture(&mut self) -> Vec<u8> {
        self.inner.capture()
    }

    pub fn gpu_timings(&mut self) -> Option<GpuTimings> {
        self.inner.read_timings()
    }
}
