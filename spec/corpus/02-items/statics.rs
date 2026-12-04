use std::sync::LazyLock;
use std::sync::atomic::{AtomicU32, Ordering};

static HITS: AtomicU32 = AtomicU32::new(0);

pub static GREETING: LazyLock<String> = LazyLock::new(|| String::from("hello"));

pub fn record_hit() {
    HITS.fetch_add(1, Ordering::Relaxed);
}
