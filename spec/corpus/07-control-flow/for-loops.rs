pub fn doubled_total(mut xs: Vec<i32>) -> i32 {
    for x in &mut xs {
        *x = *x * 2;
    }
    let mut total = 0;
    for x in &xs {
        total = total + x;
    }
    for x in xs {
        total = total + x;
    }
    total
}
