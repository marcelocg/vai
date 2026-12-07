use std::ops::Range;

pub struct Game {
    pub r#match: u32,
}

pub fn score(game: &Game, range: Range<u32>) -> u32 {
    game.r#match + range.end + u32::from(true)
}
