pub fn smallest<T: Ord>(a: T, b: T) -> T {
    if a < b {
        a
    } else {
        b
    }
}

pub fn zeros<const N: usize>() -> [u8; N] {
    [0; N]
}
