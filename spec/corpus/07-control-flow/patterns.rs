use std::cmp::Ordering;

pub enum Shape {
    Circle(f64),
    Rect { width: f64, height: f64 },
}

pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(r) => 3.0 * r * r,
        Shape::Rect { width, height } => width * height,
    }
}

pub fn is_on_axis(p: &Point) -> bool {
    match p {
        Point { x: 0, .. } | Point { y: 0, .. } => true,
        _ => false,
    }
}

pub fn sum_first_two(xs: &[i32]) -> i32 {
    match xs {
        [a, b, ..] => a + b,
        [a] => *a,
        [] => 0,
    }
}

pub fn quadrant(pair: (i32, i32)) -> u8 {
    match pair {
        (0, _) | (_, 0) => 0,
        (1.., 1..) => 1,
        _ => 2,
    }
}

pub fn word(order: Ordering) -> &'static str {
    match order {
        Ordering::Less => "less",
        Ordering::Equal => "equal",
        Ordering::Greater => "greater",
    }
}
