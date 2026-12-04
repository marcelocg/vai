pub fn is_all_zero<T>(items: &[T]) -> bool
where
    for<'a> &'a T: PartialEq<i32>,
{
    items.iter().all(|item| item == 0)
}
