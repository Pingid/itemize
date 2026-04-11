use crate::{item, macros};

/// Consume the input and flatten it into an iterator of `Item`.
///
/// Implemented for single values, `Option`, `Result`, arrays, slices,
/// standard collections, and tuples up to 12 elements. Implementations
/// compose recursively, so deeply nested structures like
/// `(T, Vec<Option<T>>)` are flattened automatically.
///
/// ```
/// use itemize::ToItems;
///
/// let items: Vec<&str> = ("a", vec!["b", "c"], Some("d")).to_items().collect();
/// assert_eq!(items, ["a", "b", "c", "d"]);
/// ```
pub trait ToItems<Item> {
    fn to_items(self) -> impl Iterator<Item = Item>;
}

impl<T, Target> ToItems<Target> for T
where
    T: item::SingleItem + Into<Target>,
{
    fn to_items(self) -> impl Iterator<Item = Target> {
        core::iter::once(self.into())
    }
}

impl<T, Target> ToItems<Target> for Option<T>
where
    T: ToItems<Target>,
{
    fn to_items(self) -> impl Iterator<Item = Target> {
        self.into_iter().flat_map(|item| item.to_items())
    }
}

impl<T, E, Target> ToItems<Target> for Result<T, E>
where
    T: ToItems<Target>,
{
    fn to_items(self) -> impl Iterator<Item = Target> {
        self.into_iter().flat_map(|item| item.to_items())
    }
}

impl<T, Target, const N: usize> ToItems<Target> for [T; N]
where
    T: ToItems<Target>,
{
    fn to_items(self) -> impl Iterator<Item = Target> {
        self.into_iter().flat_map(|item| item.to_items())
    }
}

impl<'a, T, Target: 'a> ToItems<Target> for &'a [T]
where
    &'a T: ToItems<Target>,
{
    fn to_items(self) -> impl Iterator<Item = Target> {
        self.iter().flat_map(|item| item.to_items())
    }
}

impl<'a, T, Target: 'a, const N: usize> ToItems<Target> for &'a [T; N]
where
    &'a T: ToItems<Target>,
{
    fn to_items(self) -> impl Iterator<Item = Target> {
        self.iter().flat_map(|item| item.to_items())
    }
}

macro_rules! impl_collection {
    ($collection:ty) => {
        impl<T, Target> ToItems<Target> for $collection
        where
            T: ToItems<Target>,
        {
            fn to_items(self) -> impl Iterator<Item = Target> {
                self.into_iter().flat_map(|item| item.to_items())
            }
        }
    };
}
macros::impl_with_collections!(impl_collection);

macro_rules! impl_tuple {
    ([$($name:ident : $idx:tt),+ ]) => {
        impl<Target, $($name),+> ToItems<Target> for ($($name,)+)
        where
            $($name: ToItems<Target>,)+
        {
            fn to_items(self) -> impl Iterator<Item = Target> {
                core::iter::empty()
                    $(.chain(self.$idx.to_items()))+
            }
        }
    };
}
macros::impl_with_tuples!(impl_tuple);
