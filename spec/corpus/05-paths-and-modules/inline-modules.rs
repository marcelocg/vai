pub mod geometry {
    pub mod units {
        pub fn to_cm(meters: f64) -> f64 {
            meters * 100.0
        }
    }

    pub fn area_cm(width: f64, height: f64) -> f64 {
        units::to_cm(width) * units::to_cm(height)
    }
}
