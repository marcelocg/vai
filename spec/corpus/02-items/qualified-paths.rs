pub fn first<I: Iterator>(mut items: I) -> Option<<I as Iterator>::Item> {
    items.next()
}

pub fn no_bytes() -> Vec<u8> {
    <Vec<u8> as Default>::default()
}
