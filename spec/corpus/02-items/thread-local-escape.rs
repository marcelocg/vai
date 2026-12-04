thread_local! { pub static DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; }
