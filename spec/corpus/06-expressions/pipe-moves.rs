pub fn consume(text: String) -> usize {
    text.len()
}

pub fn twice(text: String) -> usize {
    let first = consume(text);
    first + text.len()
}
