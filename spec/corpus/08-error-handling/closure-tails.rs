pub fn doubled(xs: &[i32]) -> Vec<i32> {
    xs.iter()
        .map(|x| {
            println!("doubling {x}");
            x * 2
        })
        .collect()
}
