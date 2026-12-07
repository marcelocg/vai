mod vault {
    pub struct Safe {
        code: u32,
    }

    pub fn safe() -> Safe {
        Safe { code: 1234 }
    }
}

pub fn peek() -> u32 {
    vault::safe().code
}
