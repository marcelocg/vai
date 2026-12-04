pub fn port(text: &str) -> u16 {
    text.parse::<u16>().unwrap_or(80)
}

pub fn doubled(values: &[i32]) -> Vec<i32> {
    values.iter().map(|n| n * 2).collect::<Vec<_>>()
}

pub fn buffer() -> Vec<u8> {
    Vec::<u8>::new()
}
