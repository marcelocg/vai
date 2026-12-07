pub fn get() -> HTTP {
    HTTP::Get
}

pub fn post() -> HTTP {
    HTTP.Post
}

pub enum HTTP {
    Get,
    Post,
}
