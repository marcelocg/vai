pub fn sign(n: i32) -> &'static str {
    if n > 0 {
        "positive"
    } else if n < 0 {
        "negative"
    } else {
        "zero"
    }
}

pub fn magnitude(n: i32) -> i32 {
    let size = if n < 0 { -n } else { n };
    size
}
