#[derive(Debug, Clone, Default)]
pub enum Level {
    #[default]
    Low,
    High,
}

pub struct Config {
    pub level: Level,
    #[allow(dead_code)]
    secret: String,
}

#[rustfmt::skip]
pub fn identity() -> [i32; 4] {
    [1, 0, 0, 1]
}

pub mod helpers {
    #![allow(dead_code)]

    fn unused() -> u32 {
        0
    }
}
