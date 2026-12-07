pub fn positives(xs: &[i32]) -> Vec<i32> {
    xs.iter()
        .filter_map(|x| {
            if *x <= 0 {
                return None;
            }
            Some(*x)
        })
        .collect()
}
