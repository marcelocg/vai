pub struct Selection<'a, T> {
    pub item: &'a T,
    pub label: &'a str,
}

pub enum Edit<'a> {
    Insert { at: usize, text: &'a str },
    Remove(&'a str),
    Clear,
}
