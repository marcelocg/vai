pub fn print_until_negative(xs: &[i32]) {
    xs.iter().for_each(|x| {
        if *x < 0 {
            break;
        }
        println!("{x}");
    });
}
