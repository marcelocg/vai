use std::cmp::Ordering;

pub fn stock() -> std::collections::HashMap<String, u32> {
    let mut stock = std::collections::HashMap::new();
    stock.insert(String::from("apples"), u32::MAX);
    stock
}

pub fn is_earlier(a: i64, b: i64) -> bool {
    a.cmp(&b) == Ordering::Less
}

pub fn blank() -> String {
    Default::default()
}

pub fn letter() -> Option<char> {
    char::from_u32(65)
}

pub fn circle(radius: f64) -> f64 {
    std::f64::consts::PI * radius * radius
}

pub fn drain(items: &mut Vec<u8>) -> Vec<u8> {
    std::mem::take(items)
}
