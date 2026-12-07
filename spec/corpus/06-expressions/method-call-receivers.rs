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

pub fn bumped() -> u32 {
    let counter = Counter::new();
    counter.bump();
    counter.get()
}

pub fn finished() -> u32 {
    let counter = Counter::new();
    let total = counter.finish();
    total + counter.get()
}
