pub fn describe(n: i32) -> String {
    match n {
        0 => "zero".to_string(),
        1 | 2 | 3 => "small".to_string(),
        x if x < 0 => {
            let magnitude = -x;
            format!("minus {magnitude}")
        }
        _ => "large".to_string(),
    }
}
