pub fn double(n: i32) -> i32 {
    n * 2
}

pub fn add(n: i32, m: i32) -> i32 {
    n + m
}

pub fn total(xs: &[i32]) -> i32 {
    xs.iter().sum()
}

pub fn fill(buf: &mut Vec<i32>) {
    buf.push(1);
}

pub fn run(n: i32) -> i32 {
    let mut buf = Vec::new();
    fill(&mut buf);
    let doubled = add(double(n), 3);
    let sum = total(&buf);
    doubled + sum
}
