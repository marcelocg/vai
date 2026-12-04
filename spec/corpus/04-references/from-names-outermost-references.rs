pub fn tail<'a>(rows: &'a [&str]) -> &'a [&str] {
    &rows[1..]
}
