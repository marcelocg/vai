pub fn is_digit(n: u32) -> bool {
    matches!(n, 0..=9)
}

pub fn is_empty_or_none(value: Option<&str>) -> bool {
    matches!(value, None | Some(""))
}
