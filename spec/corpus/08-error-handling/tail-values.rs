pub fn area(width: u32, height: u32) -> u32 {
    width * height
}

pub fn log_area(width: u32, height: u32) {
    println!("{}", width * height);
}

pub fn first_or_zero(xs: &[i32]) -> i32 {
    if xs.is_empty() {
        return 0;
    }
    xs[0]
}
