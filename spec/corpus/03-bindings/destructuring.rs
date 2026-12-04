pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub fn sum(p: Point, pair: (i32, i32), items: [i32; 3]) -> i32 {
    let Point { x, y } = p;
    let (mut a, b) = pair;
    let [first, ..] = items;
    a = a + b;
    x + y + a + first
}
