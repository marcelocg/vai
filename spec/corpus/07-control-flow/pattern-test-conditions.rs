pub fn pick(value: Option<i32>, fallback: Result<i32, String>) -> i32 {
    if let Some(x) = value
        && x > 3
    {
        x
    } else if let Ok(y) = fallback {
        y
    } else {
        0
    }
}

pub fn drain(mut stack: Vec<i32>) -> i32 {
    let mut total = 0;
    while let Some(top) = stack.pop() {
        total = total + top;
    }
    total
}
