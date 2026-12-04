pub fn sum_positive(xs: &[i32]) -> i32 {
    let mut total = 0;
    for x in xs {
        if *x > 0 {
            total = total + x;
        }
    }
    total
}
