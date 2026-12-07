pub fn total_twice(xs: Vec<i32>) -> i32 {
    let mut total = 0;
    for x in xs {
        total = total + x;
    }
    total + xs.len() as i32
}
