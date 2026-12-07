pub fn scaled(xs: &[i32], factor: i32) -> Vec<i32> {
    let scale = |x: &i32| x * factor;
    xs.iter().map(scale).collect()
}

pub fn answer() -> i32 {
    let make = || 42;
    make()
}
