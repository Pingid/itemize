use crate::{macros, single};

pub trait ItemCount {
    fn item_count(&self) -> usize;
}

impl<T: single::SingleItem> ItemCount for T {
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
    (() $collection:ty) => {
        impl<T: ItemCount> ItemCount for $collection {
            fn item_count(&self) -> usize {
                self.iter().map(ItemCount::item_count).sum()
            }
        }
    };
}
macros::impl_with_collections!(impl_collection!());

macro_rules! impl_tuple {
    (() [$($name:ident : $idx:tt),+ ]) => {
        impl<$($name: ItemCount),+> ItemCount for ($($name,)+) {
            fn item_count(&self) -> usize {
                0 $(+ self.$idx.item_count())+
            }
        }
    };
}
macros::impl_with_tuples!(impl_tuple!());

#[macro_export]
macro_rules! impl_item_count {
    ( [$($gen:tt)*] $t:ty $(, $($rest:tt)*)? ) => {
        impl<$($gen)*> $crate::ItemCount for $t {
            fn item_count(&self) -> usize { 1 }
        }
        $( $crate::impl_item_count!($($rest)*); )?
    };
    ( $t:ty $(, $($rest:tt)*)? ) => {
        impl $crate::ItemCount for $t {
            fn item_count(&self) -> usize { 1 }
        }
        $( $crate::impl_item_count!($($rest)*); )?
    };
    () => {};
}
