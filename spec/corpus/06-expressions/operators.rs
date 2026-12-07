pub fn check(a: i32, b: i32, flags: u8, ok: bool) -> bool {
    let sum = a + b * 2 - a % 3;
    let bits = flags & 0b1010 | 1 << 2 ^ flags >> 1;
    let wide = sum as i64;
    !ok || wide > 10 && bits != 0 && -a <= b
}

pub fn second(xs: &[i32], text: &str) -> Result<i32, std::num::ParseIntError> {
    let first: i32 = text.parse()?;
    Ok(first + xs[1])
}
