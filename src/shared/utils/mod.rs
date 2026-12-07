use std::time::Instant;

pub mod string_interner;

pub struct Timer {
    name: String,
    start: Instant,
}

impl Timer {
    pub fn start(name: String) -> Self {
        Self {
            name,
            start: Instant::now(),
        }
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        println!("{}: {:?}", self.name, self.start.elapsed());
    }
}
