pub fn label(n: u32) -> String {
    match n {
        digit @ 0..=9 => format!("digit {digit}"),
        _ => n.to_string(),
    }
}

pub fn small(value: Option<u32>) -> u32 {
    match value {
        Some(n @ 1..10) => n,
        _ => 0,
    }
}
