pub fn labels(xs: &[i32]) -> Vec<String> {
    xs.iter()
        .map(|x| {
            let doubled = x * 2;
            format!("{x} -> {doubled}")
        })
        .collect()
}

pub fn total(xs: &[i32]) -> i32 {
    xs.iter().fold(0, |acc, x| {
        let sum = acc + x;
        sum
    })
}

pub fn evens(xs: &[i32]) -> Vec<i32> {
    xs.iter()
        .copied()
        .filter(|x| {
            let half = x / 2;
            half * 2 == *x
        })
        .collect()
}
