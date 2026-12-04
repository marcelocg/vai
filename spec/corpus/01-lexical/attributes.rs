mod counter {
    #![allow(dead_code)]

    #[derive(Debug, Clone, std::default::Default)]
    struct Counter {
        #[doc(hidden)]
        count: u32,
    }

    impl Counter {
        #[rustfmt::skip]
        #[must_use]
        fn value(&self) -> u32 {
            self.count
        }
    }
}
