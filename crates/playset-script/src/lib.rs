use playset_core::{Core, Status};
use playset_scene::{Frame, Input};

pub struct Game {
    pub core: Core,
}

impl Game {
    pub fn load(_source: &str, seed: u64) -> Result<Game, String> {
        Ok(Game { core: Core::new(seed) })
    }
    pub fn step(&mut self, input: &Input) -> Result<(), String> {
        self.core.set_input(input);
        { self.core.begin_step(); self.core.end_step(); }
        Ok(())
    }
    pub fn frame(&self) -> Frame {
        self.core.frame()
    }
    pub fn status(&self) -> &Status {
        &self.core.status
    }
}
