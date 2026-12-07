pub fn padded(value: Option<Vec<u8>>) -> Vec<u8> {
    match value {
        Some(mut bytes) => {
            bytes.push(0);
            bytes
        }
        None => Vec::new(),
    }
}

pub fn length(value: Option<String>) -> usize {
    match value {
        Some(ref text) => text.len(),
        None => 0,
    }
}

pub fn reset(mut slot: Option<u32>) -> Option<u32> {
    if let Some(ref mut n) = slot {
        *n = 0;
    }
    slot
}

pub fn dot(pairs: &[(i32, i32)]) -> i32 {
    let mut sum = 0;
    for &(a, b) in pairs {
        sum = sum + a * b;
    }
    sum
}
