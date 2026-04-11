use crate::{macros, single};

pub trait AsItems<'a, Item: ?Sized + 'a> {
    fn as_items(&'a self) -> impl Iterator<Item = &'a Item>;
}

impl<'a, T, Target: ?Sized + 'a> AsItems<'a, Target> for T
where
    T: single::SingleItem + AsRef<Target>,
{
    fn as_items(&'a self) -> impl Iterator<Item = &'a Target> {
        std::iter::once(self.as_ref())
    }
}

impl<'a, T, Target: ?Sized + 'a> AsItems<'a, Target> for Option<T>
where
    T: AsItems<'a, Target>,
{
    fn as_items(&'a self) -> impl Iterator<Item = &'a Target> {
        self.iter().flat_map(|item| item.as_items())
    }
}

impl<'a, T, Target: ?Sized + 'a, const N: usize> AsItems<'a, Target> for [T; N]
where
    T: AsItems<'a, Target>,
{
    fn as_items(&'a self) -> impl Iterator<Item = &'a Target> {
        self.iter().flat_map(|item| item.as_items())
    }
}

impl<'a, T, Target: ?Sized + 'a> AsItems<'a, Target> for &'a [T]
where
    T: AsItems<'a, Target>,
{
    fn as_items(&'a self) -> impl Iterator<Item = &'a Target> {
        self.iter().flat_map(|item| item.as_items())
    }
}

macro_rules! impl_collection {
    (() $collection:ty) => {
        impl<'a, T, Target: ?Sized + 'a> AsItems<'a, Target> for $collection
        where
            T: AsItems<'a, Target>,
        {
            fn as_items(&'a self) -> impl Iterator<Item = &'a Target> {
                self.iter().flat_map(|item| item.as_items())
            }
        }
    };
}
macros::impl_with_collections!(impl_collection!());

macro_rules! impl_tuple {
    (() [$($name:ident : $idx:tt),+ ]) => {
        impl<'a, Target: ?Sized + 'a, $($name),+> AsItems<'a, Target> for ($($name,)+)
        where
            $($name: AsItems<'a, Target>,)+
        {
            fn as_items(&'a self) -> impl Iterator<Item = &'a Target> {
                std::iter::empty()
                    $(.chain(self.$idx.as_items()))+
            }
        }
    };
}
macros::impl_with_tuples!(impl_tuple!());
