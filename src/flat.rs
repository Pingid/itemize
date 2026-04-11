use crate::{macros, single};

pub trait FlattenIntoItems<Item> {
    fn flatten_into_items(self) -> impl Iterator<Item = Item>;
}

impl<T, Target> FlattenIntoItems<Target> for T
where
    T: single::SingleItem + Into<Target>,
{
    fn flatten_into_items(self) -> impl Iterator<Item = Target> {
        std::iter::once(self.into())
    }
}

impl<T, Target> FlattenIntoItems<Target> for Vec<T>
where
    T: FlattenIntoItems<Target>,
{
    fn flatten_into_items(self) -> impl Iterator<Item = Target> {
        self.into_iter().flat_map(|item| item.flatten_into_items())
    }
}

impl<T, Target, const N: usize> FlattenIntoItems<Target> for [T; N]
where
    T: FlattenIntoItems<Target>,
{
    fn flatten_into_items(self) -> impl Iterator<Item = Target> {
        self.into_iter().flat_map(|item| item.flatten_into_items())
    }
}

impl<T, Target> FlattenIntoItems<Target> for Option<T>
where
    T: FlattenIntoItems<Target>,
{
    fn flatten_into_items(self) -> impl Iterator<Item = Target> {
        self.into_iter().flat_map(|item| item.flatten_into_items())
    }
}

impl<'a, T, Target: 'a> FlattenIntoItems<Target> for &'a [T]
where
    &'a T: FlattenIntoItems<Target>,
{
    fn flatten_into_items(self) -> impl Iterator<Item = Target> {
        self.iter().flat_map(|item| item.flatten_into_items())
    }
}

impl<'a, T, Target: 'a, const N: usize> FlattenIntoItems<Target> for &'a [T; N]
where
    &'a T: FlattenIntoItems<Target>,
{
    fn flatten_into_items(self) -> impl Iterator<Item = Target> {
        self.iter().flat_map(|item| item.flatten_into_items())
    }
}

macro_rules! impl_tuple_flatten {
    (() [$($name:ident : $idx:tt),+ ]) => {
        impl<Target, $($name),+> FlattenIntoItems<Target> for ($($name,)+)
        where
            $($name: FlattenIntoItems<Target>,)+ // <-- The Recursive Bound
        {
            fn flatten_into_items(self) -> impl Iterator<Item = Target> {
                std::iter::empty()
                    $(.chain(self.$idx.flatten_into_items()))+
            }
        }
    };
}
macros::impl_with_tuples!(impl_tuple_flatten!());
