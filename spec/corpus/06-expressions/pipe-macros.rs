pub fn double(n: i32) -> i32 {
    n * 2
}

pub fn traced(n: i32, ok: bool) -> i32 {
    assert!(ok);
    double(dbg!(n))
}
