pub struct Point {
    pub x: i32,
}

impl Point {
    pub fn origin() -> Point {
        Point { x: 0 }
    }

    pub fn doubled(&self) -> i32 {
        self.x * 2 + self.x.abs()
    }
}

pub fn readings(point: &Point, names: &[String]) -> (i32, usize, usize, i32) {
    (
        point.x.abs(),
        names[0].trim().len(),
        String::from("ab").len(),
        Point::origin().x,
    )
}
