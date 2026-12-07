pub fn count_positive(xs: &[i32]) -> usize {
    let mut count = 0;
    for x in xs {
        if *x <= 0 {
            next;
        }
        count = count + 1;
    }
    count
}
