pub fn band(n: u32) -> &'static str {
    match n {
        ..10 => "one digit",
        10..=99 => "two digits",
        100..1000 => "three digits",
        1000.. => "more",
    }
}

pub fn is_small(n: u32) -> bool {
    match n {
        ..=9 => true,
        10.. => false,
    }
}
