pub fn doubled(mut buf: Vec<u8>, extra: Vec<u8>) -> Vec<u8> {
    for mut x in extra {
        x = x * 2;
        buf.push(x);
    }
    buf
}
