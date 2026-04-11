use crate::{item, macros};

/// Consume the input, convert each element via [`Into`], and return an
/// [`Iterator`] of `Item`.
///
/// Unlike [`ToItems`](crate::ToItems), this trait does not flatten nested
/// collections. Instead, it converts flat structures (single values,
/// `Option`, `Result`, arrays, slices, collections, and tuples up to 12
/// elements) where each element implements `Into<Item>`.
///
/// ```
/// use itemize::IntoItems;
///
/// let items: Vec<String> = ("a", "b").into_items().collect();
/// assert_eq!(items, ["a", "b"]);
/// ```
pub trait IntoItems<Item> {
    fn into_items(self) -> impl Iterator<Item = Item>;
}

impl<T, Target> IntoItems<Target> for T
where
    T: item::SingleItem + Into<Target>,
{
    fn into_items(self) -> impl Iterator<Item = Target> {
        core::iter::once(self.into())
    }
}

impl<T, Target> IntoItems<Target> for Option<T>
where
    T: Into<Target>,
{
    fn into_items(self) -> impl Iterator<Item = Target> {
        self.map(Into::into).into_iter()
    }
}

impl<T, E, Target> IntoItems<Target> for Result<T, E>
where
    T: Into<Target>,
{
    fn into_items(self) -> impl Iterator<Item = Target> {
        self.map(Into::into).into_iter()
    }
}

impl<T, Target, const N: usize> IntoItems<Target> for [T; N]
where
    T: Into<Target>,
{
    fn into_items(self) -> impl Iterator<Item = Target> {
        self.map(Into::into).into_iter()
    }
}

impl<'a, T, Target: 'a> IntoItems<Target> for &'a [T]
where
    &'a T: Into<Target>,
{
    fn into_items(self) -> impl Iterator<Item = Target> {
        self.iter().map(Into::into)
    }
}

impl<'a, T, Target: 'a, const N: usize> IntoItems<Target> for &'a [T; N]
where
    &'a T: Into<Target>,
{
    fn into_items(self) -> impl Iterator<Item = Target> {
        self.iter().map(Into::into)
    }
}

macro_rules! impl_collection {
    ($collection:ty) => {
        impl<T, Target> IntoItems<Target> for $collection
        where
            T: Into<Target>,
        {
            fn into_items(self) -> impl Iterator<Item = Target> {
                self.into_iter().map(Into::into)
            }
        }
    };
}
macros::impl_with_collections!(impl_collection);

macro_rules! impl_tuple {
    ([$($name:ident : $idx:tt),+ ]) => {
        impl<T, $($name),+> IntoItems<T> for ($($name,)+)
        where
            $($name: Into<T>,)+
        {
            fn into_items(self) -> impl Iterator<Item = T> {
                [$(self.$idx.into()),+].into_iter()
            }
        }
    };
}

macros::impl_with_tuples!(impl_tuple);
