pub fn rebound(pair: (i32, i32)) -> i32 {
    let (a, b) = pair;
    let (a, b) = (b, a);
    a - b
}

pub fn mutated(pair: (i32, i32)) -> i32 {
    let (mut a, b) = pair;
    a = a + b;
    a
}
