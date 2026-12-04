pub fn label(count: u32) -> usize {
    let text: &str = format!("{count} items\n");
    text.len()
}
