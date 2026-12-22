use playset_scene::{Frame, MeshData, MeshId};

pub struct Renderer {
    pub width: u32,
    pub height: u32,
}

impl Renderer {
    pub async fn new_offscreen(width: u32, height: u32) -> Result<Renderer, String> {
        Ok(Renderer { width, height })
    }
    pub fn upload_mesh(&mut self, _id: MeshId, _mesh: &MeshData) {}
    pub fn remove_mesh(&mut self, _id: MeshId) {}
    pub fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
    }
    pub fn render(&mut self, _frame: &Frame) {}
    pub fn capture(&mut self) -> Vec<u8> {
        vec![0; (self.width * self.height * 4) as usize]
    }
}
