pub fn score(grade: char) -> u32 {
    let points = match grade {
        'A' => 4,
        'B' => 3,
        _ => 0,
    };
    points * 10
}
