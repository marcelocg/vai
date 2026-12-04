pub fn band(n: u32) -> &'static str {
    match n {
        ..10 => "one digit",
        10..=99 => "two digits",
        100..1000 => "three digits",
        1000.. => "more",
    }
}
