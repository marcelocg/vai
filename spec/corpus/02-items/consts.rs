pub const MAX_RETRIES: u32 = 10;

pub fn exhausted(tries: u32) -> bool {
    tries >= MAX_RETRIES
}
