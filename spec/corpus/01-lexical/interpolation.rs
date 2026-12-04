pub fn plain() -> &'static str {
    "total"
}

pub fn line(name: &str, price: f64, r#match: u32) -> String {
    format!("{name} ({match}): {price:.2} {name:?} {:.2}", price * 1.1)
}
