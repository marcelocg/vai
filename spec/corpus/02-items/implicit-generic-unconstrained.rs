pub struct Counter {
    pub count: u32,
}

impl<T> Counter
where
    T: Clone,
{
    pub fn reset(&mut self) {
        self.count = 0;
    }
}
