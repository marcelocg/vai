pub struct Queue {
    items: Vec<i32>,
}

impl Queue {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn is_idle(&self) -> bool {
        self.items.is_empty()
    }
}
