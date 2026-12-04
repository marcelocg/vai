pub const MAX_RETRIES: u32 = 3;

pub struct HTTPServer {
    pub port: u16,
}

pub fn identity<T1>(value: T1) -> T1 {
    value
}
