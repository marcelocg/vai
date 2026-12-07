pub fn first_square_above(limit: u32) -> u32 {
    let mut n = 0;
    let square = loop {
        n = n + 1;
        if n * n > limit {
            break n * n;
        }
    };
    square
}

pub fn count_positive(xs: &[i32]) -> usize {
    let mut count = 0;
    let mut i = 0;
    while i < xs.len() {
        i = i + 1;
        if xs[i - 1] <= 0 {
            continue;
        }
        count = count + 1;
    }
    count
}
