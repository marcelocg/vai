use std::num::ParseIntError;

pub fn is_even(n: i32) -> bool {
    n % 2 == 0
}

pub fn parse_even(text: &str) -> Result<bool, ParseIntError> {
    let n: i32 = text.parse()?;
    Ok(is_even(n))
}
