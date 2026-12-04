pub fn compare(a: i32, b: i32, c: i32, d: i32) -> (bool, bool) {
    (a < b, c > d)
}

pub fn compare_next(a: i32, b: i32, c: i32, d: i32) -> (bool, bool) {
    ((a < b), c > (d + 1))
}
