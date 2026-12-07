pub fn total(xs: &[i32]) -> i32 {
    xs.iter().sum()
}

pub fn summary(xs: &[i32]) -> String {
    let largest = || xs.iter().max().copied().unwrap_or(0);
    format!("total {}, largest {}", total(xs), largest())
}
