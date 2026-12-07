pub fn keep(value: Option<String>) -> usize {
    match value {
        whole @ Some(text) => text.len() + whole.map_or(0, |w| w.len()),
        None => 0,
    }
}
