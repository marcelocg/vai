pub fn plain() -> &'static str {
    "{x} #{x}"
}

pub fn interpolated(x: i32) -> String {
    format!("{{x}} #{{x}} {{{x}}}")
}
