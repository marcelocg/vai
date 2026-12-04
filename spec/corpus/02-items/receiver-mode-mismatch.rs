pub trait Meter {
    fn reading(&self) -> u32;
}

pub struct Odometer {
    pub km: u32,
}

impl Meter for Odometer {
    fn reading(&mut self) -> u32 {
        self.km
    }
}
