use std::ffi::CStr;

pub fn letter() -> char {
    '\u{e9}'
}

pub fn byte() -> u8 {
    b'a'
}

pub fn bytes() -> &'static [u8; 3] {
    b"vai"
}

pub fn c_string() -> &'static CStr {
    c"vai"
}

pub fn quoted() -> &'static str {
    r#"say "go""#
}

pub fn raw() -> &'static str {
    r"C:\dir #{not_a_placeholder}"
}
