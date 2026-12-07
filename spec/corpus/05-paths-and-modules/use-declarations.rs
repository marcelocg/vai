use std::collections::{HashMap, HashSet};
use std::cmp::Ordering::*;
use std::fmt::Display as Show;
use std::fmt::Write as _;

mod shapes {
    pub struct Square {
        pub side: u32,
    }
}

pub use shapes::Square;

pub fn count(words: &[String]) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in words {
        *counts.entry(word.clone()).or_insert(0) += 1;
    }
    counts
}

pub fn unique(words: &[String]) -> usize {
    words.iter().collect::<HashSet<_>>().len()
}

pub fn is_smaller(a: &Square, b: &Square) -> bool {
    a.side.cmp(&b.side) == Less
}

pub fn render(value: impl Show) -> String {
    let mut out = String::new();
    write!(out, "[{value}]").unwrap();
    out
}
