pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub fn flat(p: Point) -> Point {
    Point { y: 0, ..p }
}

pub fn first(xs: &[i32]) -> i32 {
    match &xs[..] {
        [x, ..] => *x,
        [] => 0,
    }
}
