pub struct SchmittTrigger {
    state: bool,
    off_threshold: f32,
    on_threshold: f32,
}

impl Default for SchmittTrigger {
    fn default() -> Self {
        Self { state: false, off_threshold: 0.1, on_threshold: 1.0 }
    }
}

impl SchmittTrigger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn process(&mut self, input: f32) -> bool {
        if self.state {
            if input <= self.off_threshold {
                self.state = false;
            }
        } else if input >= self.on_threshold {
            self.state = true;
            return true; // Rising edge
        }
        false
    }

    pub fn is_high(&self) -> bool {
        self.state
    }
}

#[cfg(test)]
#[path = "util.test.rs"]
mod tests;
