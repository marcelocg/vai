pub struct Counter {
    count: u32,
}

impl Counter {
    pub fn new() -> Counter {
        Counter { count: 0 }
    }

    pub fn get(&self) -> u32 {
        self.count
    }

    pub fn bump(&mut self) {
        self.count = self.count + 1;
    }

    pub fn finish(self) -> u32 {
        self.count
    }
}

pub fn run() -> u32 {
    let mut counter = Counter::new();
    counter.bump();
    let before = counter.get();
    before + counter.finish()
}
