pub fn lengths(xs: &[i32]) -> [usize; 6] {
    [
        xs[1..=2].len(),
        xs[1..2].len(),
        xs[1..].len(),
        xs[1..].len(),
        xs[..=2].len(),
        xs[..2].len(),
    ]
}

pub fn sum(xs: &[i32]) -> i32 {
    let mut total = 0;
    for i in 0..xs.len() {
        total = total + xs[i];
    }
    total
}
