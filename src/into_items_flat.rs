use crate::{macros, single};

pub trait IntoItemsFlat<Item> {
    fn into_items_flat(self) -> impl Iterator<Item = Item>;
}

impl<T, Target> IntoItemsFlat<Target> for T
where
    T: single::SingleItem + Into<Target>,
{
    fn into_items_flat(self) -> impl Iterator<Item = Target> {
        std::iter::once(self.into())
    }
}

impl<T, Target> IntoItemsFlat<Target> for Vec<T>
where
    T: IntoItemsFlat<Target>,
{
    fn into_items_flat(self) -> impl Iterator<Item = Target> {
        self.into_iter().flat_map(|item| item.into_items_flat())
    }
}

impl<T, Target, const N: usize> IntoItemsFlat<Target> for [T; N]
where
    T: IntoItemsFlat<Target>,
{
    fn into_items_flat(self) -> impl Iterator<Item = Target> {
        self.into_iter().flat_map(|item| item.into_items_flat())
    }
}

impl<T, Target> IntoItemsFlat<Target> for Option<T>
where
    T: IntoItemsFlat<Target>,
{
    fn into_items_flat(self) -> impl Iterator<Item = Target> {
        self.into_iter().flat_map(|item| item.into_items_flat())
    }
}

impl<'a, T, Target: 'a> IntoItemsFlat<Target> for &'a [T]
where
    &'a T: IntoItemsFlat<Target>,
{
    fn into_items_flat(self) -> impl Iterator<Item = Target> {
        self.iter().flat_map(|item| item.into_items_flat())
    }
}

impl<'a, T, Target: 'a, const N: usize> IntoItemsFlat<Target> for &'a [T; N]
where
    &'a T: IntoItemsFlat<Target>,
{
    fn into_items_flat(self) -> impl Iterator<Item = Target> {
        self.iter().flat_map(|item| item.into_items_flat())
    }
}

macro_rules! impl_tuple_flatten {
    (() [$($name:ident : $idx:tt),+ ]) => {
        impl<Target, $($name),+> IntoItemsFlat<Target> for ($($name,)+)
        where
            $($name: IntoItemsFlat<Target>,)+ // <-- The Recursive Bound
        {
            fn into_items_flat(self) -> impl Iterator<Item = Target> {
                std::iter::empty()
                    $(.chain(self.$idx.into_items_flat()))+
            }
        }
    };
}
macros::impl_with_tuples!(impl_tuple_flatten!());
