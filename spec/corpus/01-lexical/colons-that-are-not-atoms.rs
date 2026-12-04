pub const LIMIT: f64 = 1.5;

pub struct Point {
    pub x: f64,
}

pub fn show(limit: f64) -> String {
    let e: f64 = std::f64::consts::E;
    let p = Point { x: limit };
    format!("{e:e} {}", p.x)
}
