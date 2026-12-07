pub fn parse_pair(text: &str) -> Result<(i32, i32), std::num::ParseIntError> {
    let (left, right) = text.split_once(',').unwrap_or((text, "0"));
    Ok((left.trim().parse()?, right.trim().parse()?))
}

pub fn first_line_empty(text: &str) -> Option<bool> {
    Some(text.lines().next()?.trim().is_empty())
}
