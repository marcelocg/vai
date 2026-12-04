use std::fmt::Debug;

pub trait Describe {
    fn describe(&self) -> String;
}

pub struct Wrapper<T> {
    pub inner: T,
}

impl<T> Wrapper<T> {
    pub fn into_inner(self) -> T {
        self.inner
    }
}

impl<T> Describe for Wrapper<T>
where
    T: Debug + Clone,
{
    fn describe(&self) -> String {
        format!("{:?}", self.inner)
    }
}

pub fn largest<T>(a: T, b: T) -> T
where
    T: Ord,
{
    if a > b {
        a
    } else {
        b
    }
}

pub fn boxed<T1>(value: T1) -> Box<T1> {
    Box::new(value)
}
