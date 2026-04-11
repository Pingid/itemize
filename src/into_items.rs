use crate::{macros, single};

pub trait IntoItems<Item> {
    fn into_items(self) -> impl Iterator<Item = Item>;
}

impl<T, Target> IntoItems<Target> for T
where
    T: single::SingleItem + Into<Target>,
{
    fn into_items(self) -> impl Iterator<Item = Target> {
        core::iter::once(self.into())
    }
}

impl<T, Target> IntoItems<Target> for Option<T>
where
    T: IntoItems<Target>,
{
    fn into_items(self) -> impl Iterator<Item = Target> {
        self.into_iter().flat_map(|item| item.into_items())
    }
}

impl<T, E, Target> IntoItems<Target> for Result<T, E>
where
    T: IntoItems<Target>,
{
    fn into_items(self) -> impl Iterator<Item = Target> {
        self.into_iter().flat_map(|item| item.into_items())
    }
}

impl<T, Target, const N: usize> IntoItems<Target> for [T; N]
where
    T: IntoItems<Target>,
{
    fn into_items(self) -> impl Iterator<Item = Target> {
        self.into_iter().flat_map(|item| item.into_items())
    }
}

impl<'a, T, Target: 'a> IntoItems<Target> for &'a [T]
where
    &'a T: IntoItems<Target>,
{
    fn into_items(self) -> impl Iterator<Item = Target> {
        self.iter().flat_map(|item| item.into_items())
    }
}

impl<'a, T, Target: 'a, const N: usize> IntoItems<Target> for &'a [T; N]
where
    &'a T: IntoItems<Target>,
{
    fn into_items(self) -> impl Iterator<Item = Target> {
        self.iter().flat_map(|item| item.into_items())
    }
}

macro_rules! impl_collection {
    (() $collection:ty) => {
        impl<T, Target> IntoItems<Target> for $collection
        where
            T: IntoItems<Target>,
        {
            fn into_items(self) -> impl Iterator<Item = Target> {
                self.into_iter().flat_map(|item| item.into_items())
            }
        }
    };
}
macros::impl_with_collections!(impl_collection!());

macro_rules! impl_tuple {
    (() [$($name:ident : $idx:tt),+ ]) => {
        impl<Target, $($name),+> IntoItems<Target> for ($($name,)+)
        where
            $($name: IntoItems<Target>,)+ // <-- The Recursive Bound
        {
            fn into_items(self) -> impl Iterator<Item = Target> {
                core::iter::empty()
                    $(.chain(self.$idx.into_items()))+
            }
        }
    };
}
macros::impl_with_tuples!(impl_tuple!());

#[macro_export]
macro_rules! impl_into_items {
    ( [$($gen:tt)*] $t:ty $(, $($rest:tt)*)? ) => {
        impl<$($gen)*> $crate::IntoItems<$t> for $t {
            fn into_items(self) -> impl Iterator<Item = $t> {
                core::iter::once(self)
            }
        }
        $( $crate::impl_into_items!($($rest)*); )?
    };
    ( $t:ty $(, $($rest:tt)*)? ) => {
        impl $crate::IntoItems<$t> for $t {
            fn into_items(self) -> impl Iterator<Item = $t> {
                core::iter::once(self)
            }
        }
        $( $crate::impl_into_items!($($rest)*); )?
    };
    () => {};
}
