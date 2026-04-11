use crate::{macros, single};

pub trait IntoItems<Item> {
    fn into_items(self) -> impl ExactSizeIterator<Item = Item>;
}

impl<T, Target> IntoItems<Target> for Vec<T>
where
    T: Into<Target>,
{
    fn into_items(self) -> impl ExactSizeIterator<Item = Target> {
        self.into_iter().map(Into::into)
    }
}

impl<T, Target, const N: usize> IntoItems<Target> for [T; N]
where
    T: Into<Target>,
{
    fn into_items(self) -> impl ExactSizeIterator<Item = Target> {
        self.map(Into::into).into_iter()
    }
}

impl<T, Target> IntoItems<Target> for Option<T>
where
    T: Into<Target>,
{
    fn into_items(self) -> impl ExactSizeIterator<Item = Target> {
        self.map(Into::into).into_iter()
    }
}

impl<'a, T, Target: 'a> IntoItems<Target> for &'a [T]
where
    &'a T: Into<Target>,
{
    fn into_items(self) -> impl ExactSizeIterator<Item = Target> {
        self.iter().map(Into::into)
    }
}

impl<'a, T, Target: 'a, const N: usize> IntoItems<Target> for &'a [T; N]
where
    &'a T: Into<Target>,
{
    fn into_items(self) -> impl ExactSizeIterator<Item = Target> {
        self.iter().map(Into::into)
    }
}

macro_rules! impl_into_items_for_collection {
    ($($col:ty),+ $(,)?) => {$(
        impl<T, Target> IntoItems<Target> for $col
        where
            T: Into<Target>,
        {
            fn into_items(self) -> impl ExactSizeIterator<Item = Target> {
                self.into_iter().map(Into::into)
            }
        }
    )+};
}

impl_into_items_for_collection!(
    std::collections::VecDeque<T>,
    std::collections::BTreeSet<T>,
    std::collections::LinkedList<T>,
    std::collections::HashSet<T>,
    std::collections::BinaryHeap<T>,
);

macro_rules! impl_tuples_into_items {
    (() [$($name:ident : $idx:tt),+ ]) => {
        impl<T, $($name),+> IntoItems<T> for ($($name,)+)
        where
            $($name: Into<T>,)+
        {
            fn into_items(self) -> impl ExactSizeIterator<Item = T> {
                [$(self.$idx.into()),+].into_iter()
            }
        }
    };
}

macros::impl_with_tuples!(impl_tuples_into_items!());

impl<T, Target> IntoItems<Target> for T
where
    T: single::SingleItem + Into<Target>,
{
    fn into_items(self) -> impl ExactSizeIterator<Item = Target> {
        std::iter::once(self.into())
    }
}
