pub fn volume() -> i64 {
    let width = 3;
    let depth: i64 = 2;
    let mut height = 1;
    height = height + 4;
    width * depth * height
}
