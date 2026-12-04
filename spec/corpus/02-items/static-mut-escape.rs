static mut HITS: u32 = 0;

pub fn record_hit() {
    { unsafe { HITS += 1 }; }
}
