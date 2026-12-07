pub mod config {
    pub const LIMIT: u32 = 10;

    pub struct Settings {
        pub limit: u32,
    }

    impl Settings {
        pub fn new() -> Self {
            Self {
                limit: crate::config::LIMIT,
            }
        }

        pub fn strict() -> Self {
            Self::new()
        }
    }

    pub mod defaults {
        pub fn limit() -> u32 {
            super::LIMIT
        }
    }
}

pub fn settings() -> config::Settings {
    config::Settings::strict()
}
