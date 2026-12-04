pub fn span(xs: &[usize]) -> usize {
    let (first, last) = xs.len();
    last - first
}
