pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub fn points(y: i32) -> Vec<Point> {
    let origin = Point { x: 0, y: 0 };
    let raised = Point { y, ..origin };
    vec![origin, raised]
}

pub fn arrays() -> ([i32; 3], [u8; 4]) {
    ([1, 2, 3], [0; 4])
}
