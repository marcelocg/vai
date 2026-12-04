pub fn tail<'a, 'b>(rows: &'a [&'b str]) -> &'a [&'b str] {
    &rows[1..]
}
