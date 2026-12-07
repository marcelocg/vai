pub fn squared(n: i32) -> i32 {
    let square = |x: i32| -> i64 {
        let wide = x as i64;
        wide * wide
    };
    let report = || {
        println!("squaring {n}");
        n
    };
    square(report()) as i32
}
