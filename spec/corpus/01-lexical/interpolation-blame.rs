pub struct Point {
    pub x: i32,
}

pub fn label(count: u32) -> usize {
    let text: &str = format!("{count} items");
    text.len()
}

pub fn show(p: Point) -> String {
    format!("at {p}")
}
