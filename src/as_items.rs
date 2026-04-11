use crate::{item, macros};

/// Iterate over references to items (`&Item`) without consuming the input.
///
/// Like [`ToItems`](crate::ToItems) but borrows instead of consuming.
/// Implemented for single values, `Option`, `Result`, arrays, slices,
/// standard collections, and tuples up to 12 elements. Composes
/// recursively to flatten nested structures.
///
/// ```
/// use itemize::AsItems;
///
/// let data = ("hello", vec!["world"]);
/// let items: Vec<&str> = data.as_items().collect();
/// assert_eq!(items, ["hello", "world"]);
/// ```
pub trait AsItems<Item: ?Sized> {
    fn as_items<'a>(&'a self) -> impl Iterator<Item = &'a Item>
    where
        Item: 'a;
}

impl<T, Target: ?Sized> AsItems<Target> for T
where
    T: item::SingleItem + AsRef<Target>,
{
    fn as_items<'a>(&'a self) -> impl Iterator<Item = &'a Target>
    where
        Target: 'a,
    {
        core::iter::once(self.as_ref())
    }
}

impl<T, Target: ?Sized> AsItems<Target> for Option<T>
where
    T: AsItems<Target>,
{
    fn as_items<'a>(&'a self) -> impl Iterator<Item = &'a Target>
    where
        Target: 'a,
    {
        self.iter().flat_map(|item| item.as_items())
    }
}

impl<T, E, Target: ?Sized> AsItems<Target> for Result<T, E>
where
    T: AsItems<Target>,
{
    fn as_items<'a>(&'a self) -> impl Iterator<Item = &'a Target>
    where
        Target: 'a,
    {
        self.iter().flat_map(|item| item.as_items())
    }
}

impl<T, Target: ?Sized, const N: usize> AsItems<Target> for [T; N]
where
    T: AsItems<Target>,
{
    fn as_items<'a>(&'a self) -> impl Iterator<Item = &'a Target>
    where
        Target: 'a,
    {
        self.iter().flat_map(|item| item.as_items())
    }
}

impl<T, Target: ?Sized> AsItems<Target> for [T]
where
    T: AsItems<Target>,
{
    fn as_items<'a>(&'a self) -> impl Iterator<Item = &'a Target>
    where
        Target: 'a,
    {
        self.iter().flat_map(|item| item.as_items())
    }
}

impl<T, Target: ?Sized> AsItems<Target> for &[T]
where
    T: AsItems<Target>,
{
    fn as_items<'a>(&'a self) -> impl Iterator<Item = &'a Target>
    where
        Target: 'a,
    {
        (*self).iter().flat_map(|item| item.as_items())
    }
}

impl<T, Target: ?Sized, const N: usize> AsItems<Target> for &[T; N]
where
    T: AsItems<Target>,
{
    fn as_items<'a>(&'a self) -> impl Iterator<Item = &'a Target>
    where
        Target: 'a,
    {
        (*self).iter().flat_map(|item| item.as_items())
    }
}

macro_rules! impl_collection {
    ($collection:ty) => {
        impl<T, Target: ?Sized> AsItems<Target> for $collection
        where
            T: AsItems<Target>,
        {
            fn as_items<'a>(&'a self) -> impl Iterator<Item = &'a Target>
            where
                Target: 'a,
            {
                self.iter().flat_map(|item| item.as_items())
            }
        }
    };
}
macros::impl_with_collections!(impl_collection);

macro_rules! impl_tuple {
    ([$first_name:ident : $first_idx:tt $(, $name:ident : $idx:tt)* ]) => {
        impl<Target: ?Sized, $first_name, $($name),*> AsItems<Target> for ($first_name, $($name,)*)
        where
            $first_name: AsItems<Target>,
            $($name: AsItems<Target>,)*
        {
            fn as_items<'a>(&'a self) -> impl Iterator<Item = &'a Target>
            where
                Target: 'a,
            {
                self.$first_idx.as_items()
                    $(.chain(self.$idx.as_items()))*
            }
        }
    };
}
macros::impl_with_tuples!(impl_tuple);
