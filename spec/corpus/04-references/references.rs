pub fn total(scores: &[u32]) -> u32 {
    scores.iter().sum()
}

pub fn double(score: &mut u32) {
    *score *= 2;
}

pub fn final_total() -> u32 {
    let mut scores = vec![70, 20];
    double(&mut scores[0]);
    total(&scores)
}
