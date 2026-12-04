pub fn first_after_push(mut scores: Vec<u32>) -> u32 {
    let first = &scores[0];
    scores.push(10);
    *first
}
