pub fn total(scores: &[u32]) -> u32 {
    scores.iter().sum()
}

pub fn final_total(scores: Vec<u32>) -> u32 {
    total(scores)
}
