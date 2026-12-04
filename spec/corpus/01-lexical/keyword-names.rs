use std::ops::Range;

pub fn shifted_end(r#let: usize, r: Range<usize>) -> usize {
    let end = r.end;
    end + r#let
}
