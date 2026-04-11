use crate::{item, macros};

/// Count the total number of leaf items in a nested structure.
///
/// Traverses the same recursive structure as [`ToItems`](crate::ToItems)
/// without allocating an iterator, returning the total count. Useful for
/// pre-allocating space before iteration.
///
/// ```
/// use itemize::ItemCount;
///
/// let tree = ("a", vec!["b", "c"], Some("d"), None::<&str>);
/// assert_eq!(tree.item_count(), 4);
/// ```
pub trait ItemCount {
    fn item_count(&self) -> usize;
}

impl<T: item::SingleItem> ItemCount for T {
    fn item_count(&self) -> usize {
        1
    }
}

impl<T: ItemCount> ItemCount for Option<T> {
    fn item_count(&self) -> usize {
        self.as_ref().map_or(0, ItemCount::item_count)
    }
}

impl<T, E> ItemCount for Result<T, E>
where
    T: ItemCount,
{
    fn item_count(&self) -> usize {
        self.as_ref().map_or(0, ItemCount::item_count)
    }
}

impl<T: ItemCount, const N: usize> ItemCount for [T; N] {
    fn item_count(&self) -> usize {
        self.iter().map(ItemCount::item_count).sum()
    }
}

impl<T: ItemCount> ItemCount for [T] {
    fn item_count(&self) -> usize {
        self.iter().map(ItemCount::item_count).sum()
    }
}

macro_rules! impl_collection {
    ($collection:ty) => {
        impl<T: ItemCount> ItemCount for $collection {
            fn item_count(&self) -> usize {
                self.iter().map(ItemCount::item_count).sum()
            }
        }
    };
}
macros::impl_with_collections!(impl_collection);

macro_rules! impl_tuple {
    ([$($name:ident : $idx:tt),+]) => {
        impl<$($name: ItemCount),+> ItemCount for ($($name,)+) {
            fn item_count(&self) -> usize {
                0 $(+ self.$idx.item_count())+
            }
        }
    };
}
macros::impl_with_tuples!(impl_tuple);
