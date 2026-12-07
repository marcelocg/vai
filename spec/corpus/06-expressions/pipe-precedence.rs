pub fn double(n: i32) -> i32 {
    n * 2
}

pub fn read(path: &str) -> Result<String, String> {
    Ok(path.to_uppercase())
}

pub fn parse(text: String) -> Result<usize, String> {
    Ok(text.len())
}

pub fn size(path: &str) -> Result<usize, String> {
    Ok(parse(read(path)?)?)
}

pub fn check(n: i32, limit: i32) -> bool {
    double(-n) > limit && double(n * 2) != 0
}

pub fn window(lo: i32, hi: i32) -> std::ops::Range<i32> {
    double(lo)..hi
}
