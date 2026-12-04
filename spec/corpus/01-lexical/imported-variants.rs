use Status::*;

pub enum Status {
    Open,
    Closed,
}

pub fn is_open(status: Status) -> bool {
    match status {
        Open => true,
        Closed => false,
    }
}
