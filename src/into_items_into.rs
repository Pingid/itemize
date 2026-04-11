use crate::{macros, single};

pub trait IntoItemsInto<Item> {
    fn into_items_into(self) -> impl ExactSizeIterator<Item = Item>;
}

impl<T, Target> IntoItemsInto<Target> for T
where
    T: single::SingleItem + Into<Target>,
{
    fn into_items_into(self) -> impl ExactSizeIterator<Item = Target> {
        core::iter::once(self.into())
    }
}

impl<T, Target> IntoItemsInto<Target> for Option<T>
where
    T: Into<Target>,
{
    fn into_items_into(self) -> impl ExactSizeIterator<Item = Target> {
        self.map(Into::into).into_iter()
    }
}

impl<T, E, Target> IntoItemsInto<Target> for Result<T, E>
where
    T: Into<Target>,
{
    fn into_items_into(self) -> impl ExactSizeIterator<Item = Target> {
        self.map(Into::into).into_iter()
    }
}

impl<T, Target, const N: usize> IntoItemsInto<Target> for [T; N]
where
    T: Into<Target>,
{
    fn into_items_into(self) -> impl ExactSizeIterator<Item = Target> {
        self.map(Into::into).into_iter()
    }
}

impl<'a, T, Target: 'a> IntoItemsInto<Target> for &'a [T]
where
    &'a T: Into<Target>,
{
    fn into_items_into(self) -> impl ExactSizeIterator<Item = Target> {
        self.iter().map(Into::into)
    }
}

impl<'a, T, Target: 'a, const N: usize> IntoItemsInto<Target> for &'a [T; N]
where
    &'a T: Into<Target>,
{
    fn into_items_into(self) -> impl ExactSizeIterator<Item = Target> {
        self.iter().map(Into::into)
    }
}

macro_rules! impl_collection {
    (() $collection:ty) => {
        impl<T, Target> IntoItemsInto<Target> for $collection
        where
            T: Into<Target>,
        {
            fn into_items_into(self) -> impl ExactSizeIterator<Item = Target> {
                self.into_iter().map(Into::into)
            }
        }
    };
}
macros::impl_with_collections!(impl_collection!());

macro_rules! impl_tuple {
    (() [$($name:ident : $idx:tt),+ ]) => {
        impl<T, $($name),+> IntoItemsInto<T> for ($($name,)+)
        where
            $($name: Into<T>,)+
        {
            fn into_items_into(self) -> impl ExactSizeIterator<Item = T> {
                [$(self.$idx.into()),+].into_iter()
            }
        }
    };
}

macros::impl_with_tuples!(impl_tuple!());

#[macro_export]
macro_rules! impl_into_items_into {
    ( [$($gen:tt)*] $t:ty $(, $($rest:tt)*)? ) => {
        impl<$($gen)*, Target> $crate::IntoItemsInto<Target> for $t
        where
            $t: Into<Target>
        {
            fn into_items_into(self) -> impl ExactSizeIterator<Item = Target> {
                core::iter::once(self.into())
            }
        }
        $( $crate::impl_into_items_into!($($rest)*); )?
    };
    ( $t:ty $(, $($rest:tt)*)? ) => {
        impl<Target> $crate::IntoItemsInto<Target> for $t
        where
            $t: Into<Target>
        {
            fn into_items_into(self) -> impl ExactSizeIterator<Item = Target> {
                core::iter::once(self.into())
            }
        }
        $( $crate::impl_into_items_into!($($rest)*); )?
    };
    () => {};
}
