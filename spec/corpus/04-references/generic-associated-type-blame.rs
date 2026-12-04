pub trait View {
    type Output<'a>
    where
        Self: 'a;

    fn view<'a>(source: &'a Self) -> Self::Output<'a>;
}

pub struct Cached<V: View> {
    pub output: V::Output<'static>,
}
