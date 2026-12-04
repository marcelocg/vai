pub trait Source {
    type Item;

    fn pull(&mut self) -> Option<Self::Item>;
}

pub struct Countdown {
    pub left: u32,
}

impl Source for Countdown {
    type Item = u32;

    fn pull(&mut self) -> Option<u32> {
        if self.left == 0 {
            None
        } else {
            self.left -= 1;
            Some(self.left)
        }
    }
}

pub fn pull_one<S: Source<Item = u32>>(source: &mut S) -> Option<u32> {
    source.pull()
}
