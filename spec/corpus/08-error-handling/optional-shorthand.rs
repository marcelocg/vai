pub struct User {
    pub id: u32,
    pub name: String,
    pub nickname: Option<String>,
}

pub fn find(users: &[User], id: u32) -> Option<&User> {
    users.iter().find(|u| u.id == id)
}

pub fn is_cached(cache: &Option<User>) -> bool {
    cache.is_some()
}

pub fn names(users: &[User]) -> Option<Vec<String>> {
    if users.is_empty() {
        None
    } else {
        Some(users.iter().map(|u| u.name.clone()).collect())
    }
}

pub fn nicknames(users: &[User]) -> Vec<Option<&String>> {
    users.iter().map(|u| u.nickname.as_ref()).collect()
}

pub fn parsed(text: &str) -> Option<Option<i32>> {
    Some(text.parse().ok())
}

pub fn same(value: Option<i32>) -> Option<i32> {
    value
}
