pub struct Range<T> {
    pub low: T,
    pub high: T,
}

impl<T: Ord> Range<T> {
    pub fn contains(&self, value: &T) -> bool {
        *value >= self.low && *value <= self.high
    }
}

pub fn smallest<T: Ord>(a: T, b: T) -> T {
    if a < b {
        a
    } else {
        b
    }
}

pub fn zeros<const N: usize>() -> [u8; N] {
    [0; N]
}
