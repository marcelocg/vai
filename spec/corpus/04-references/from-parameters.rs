pub fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() > right.len() {
        left
    } else {
        right
    }
}

pub fn without_prefix<'a>(text: &'a str, prefix: &str) -> &'a str {
    text.strip_prefix(prefix).unwrap_or(text)
}

pub fn slot<'a>(scores: &'a mut [u32], index: &usize) -> &'a mut u32 {
    &mut scores[*index]
}
