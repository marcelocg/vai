pub fn labels(xs: &[i32]) -> Vec<String> {
    xs.iter().map(|x| {
        let doubled = x * 2;
        format!("{x} -> {doubled}")
    })
}
