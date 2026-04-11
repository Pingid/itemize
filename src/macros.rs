macro_rules! impl_with_tuples {
    ($callback:ident) => {
        $callback!([T0:0]);
        $callback!([T0:0, T1:1]);
        $callback!([T0:0, T1:1, T2:2]);
        $callback!([T0:0, T1:1, T2:2, T3:3]);
        $callback!([T0:0, T1:1, T2:2, T3:3, T4:4]);
        $callback!([T0:0, T1:1, T2:2, T3:3, T4:4, T5:5]);
        $callback!([T0:0, T1:1, T2:2, T3:3, T4:4, T5:5, T6:6]);
        $callback!([T0:0, T1:1, T2:2, T3:3, T4:4, T5:5, T6:6, T7:7]);
        $callback!([T0:0, T1:1, T2:2, T3:3, T4:4, T5:5, T6:6, T7:7, T8:8]);
        $callback!([T0:0, T1:1, T2:2, T3:3, T4:4, T5:5, T6:6, T7:7, T8:8, T9:9]);
        $callback!([T0:0, T1:1, T2:2, T3:3, T4:4, T5:5, T6:6, T7:7, T8:8, T9:9, T10:10]);
        $callback!([T0:0, T1:1, T2:2, T3:3, T4:4, T5:5, T6:6, T7:7, T8:8, T9:9, T10:10, T11:11]);
    };
}
pub(crate) use impl_with_tuples;

macro_rules! impl_with_collections {
    ($callback:ident) => {
        $callback!(alloc::vec::Vec<T>);
        $callback!(alloc::collections::VecDeque<T>);
        $callback!(alloc::collections::BTreeSet<T>);
        $callback!(alloc::collections::LinkedList<T>);
        $callback!(alloc::collections::BinaryHeap<T>);
    };
}
pub(crate) use impl_with_collections;

/// Safely implements the item-flattening traits for custom domain types.
///
/// Due to Rust's **Orphan Rule** and trait coherence laws, providing blanket
/// implementations (e.g., `impl<T> AsItems for T`) causes `E0119` conflicts
/// when downstream crates try to flatten collections of references. This macro
/// sidesteps that limitation by generating **discrete, 1:1 trait implementations** /// for your specific types, completely avoiding generic overlap.
///
/// You can use this macro to implement a single specific trait, or generate
/// implementations for the entire suite (`ToItems`, `ToItemsWith`, `IntoItems`,
/// `AsItems`, `ItemCount`) at once.
///
/// # Generics Syntax
/// If your type requires lifetimes or type generics, you **must** enclose the
/// generic parameters in square brackets immediately preceding the type:
/// * `['a] MyStruct<'a>`
/// * `['a, T] MyComplexStruct<'a, T>`
///
/// # Examples
///
/// **1. Implementing all traits
///
/// Omitting the `Trait for` prefix acts as a catch-all, automatically
/// implementing the entire suite of item traits for the provided types.
/// ```rust
/// use itemize::impl_items;
///
/// struct Literal(i32);
/// struct Ident<'a>(&'a str);
///
/// impl_items!(Literal, ['a] Ident<'a>);
/// ```
///
/// **2. Implementing specific individual traits**
///
/// You can specify exactly which trait to implement using the `<Trait> for` syntax.
/// This reads naturally and allows for granular opt-ins.
/// ```rust
/// use itemize::impl_items;
///
/// struct Token;
/// struct Expression<'a>(&'a str);
///
/// impl_items!(ItemCount for Token);
/// impl_items!(AsItems for Token, ['a] Expression<'a>);
/// ```
#[macro_export]
macro_rules! impl_items {
    (ToItems for $($gen:tt)*) => { $crate::for_each_type!(__inner_to_items, $($gen)*); };
    (ToItemsWith for $($gen:tt)*) => { $crate::for_each_type!(__inner_to_items_with, $($gen)*); };
    (IntoItems for $($gen:tt)*) => { $crate::for_each_type!(__inner_into_items, $($gen)*); };
    (AsItems for $($gen:tt)*) => { $crate::for_each_type!(__inner_as_items, $($gen)*); };
    (ItemCount for $($gen:tt)*) => { $crate::for_each_type!(__inner_item_count, $($gen)*); };
    ($($gen:tt)*) => {
        $crate::impl_items!(ToItems for $($gen)*);
        $crate::impl_items!(ToItemsWith for $($gen)*);
        $crate::impl_items!(IntoItems for $($gen)*);
        $crate::impl_items!(AsItems for $($gen)*);
        $crate::impl_items!(ItemCount for $($gen)*);
    }
}

#[doc(hidden)]
#[macro_export]
macro_rules! for_each_type {
    ($mac:ident $(,)?) => {};
    ($mac:ident, [$($gen:tt)*] $t:ty $(, $($rest:tt)*)?) => {
        $crate::$mac!( [$($gen)*] $t );
        $crate::for_each_type!($mac $(, $($rest)*)?);
    };
    ($mac:ident, $t:ty $(, $($rest:tt)*)?) => {
        $crate::$mac!( [] $t );
        $crate::for_each_type!($mac $(, $($rest)*)?);
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __inner_to_items {
    ( [$($gen:tt)+] $t:ty ) => {
        impl<$($gen)+> $crate::ToItems<$t> for $t {
            fn to_items(self) -> impl Iterator<Item = $t> {
                core::iter::once(self)
            }
        }
    };
    ( [] $t:ty ) => {
        impl $crate::ToItems<$t> for $t {
            fn to_items(self) -> impl Iterator<Item = $t> {
                core::iter::once(self)
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __inner_to_items_with {
    ( [$($gen:tt)+] $t:ty ) => {
        impl<$($gen)+, Ctx> $crate::ToItemsWith<$t, Ctx> for $t {
            fn to_items_with(self, _ctx: &Ctx) -> impl Iterator<Item = $t> {
                core::iter::once(self)
            }
        }
    };
    ( [] $t:ty ) => {
        impl<Ctx> $crate::ToItemsWith<$t, Ctx> for $t {
            fn to_items_with(self, _ctx: &Ctx) -> impl Iterator<Item = $t> {
                core::iter::once(self)
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __inner_into_items {
    ( [$($gen:tt)+] $t:ty ) => {
        impl<$($gen)+, Target> $crate::IntoItems<Target> for $t where $t: Into<Target> {
            fn into_items(self) -> impl Iterator<Item = Target> {
                core::iter::once(self.into())
            }
        }
    };
    ( [] $t:ty ) => {
        impl<Target> $crate::IntoItems<Target> for $t where $t: Into<Target> {
            fn into_items(self) -> impl Iterator<Item = Target> {
                core::iter::once(self.into())
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __inner_as_items {
    ( [$($gen:tt)+] $t:ty ) => {
        impl<$($gen)+> $crate::AsItems<$t> for $t {
            fn as_items<'__a>(&'__a self) -> impl Iterator<Item = &'__a $t>
            where
                $t: '__a,
            {
                core::iter::once(self)
            }
        }
    };
    ( [] $t:ty ) => {
        impl $crate::AsItems<$t> for $t {
            fn as_items<'__a>(&'__a self) -> impl Iterator<Item = &'__a $t>
            where
                $t: '__a,
            {
                core::iter::once(self)
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __inner_item_count {
    ( [$($gen:tt)+] $t:ty ) => {
        impl<$($gen)+> $crate::ItemCount for $t {
            fn item_count(&self) -> usize { 1 }
        }
    };
    ( [] $t:ty ) => {
        impl $crate::ItemCount for $t {
            fn item_count(&self) -> usize { 1 }
        }
    };
}

#[cfg(test)]
mod tests {

    #[test]
    #[allow(dead_code)]
    fn test_impl_items() {
        struct T1;
        struct T2<T>(T);
        struct T3<'a, T>(&'a T);

        impl_items!(
            T1,
            [T] T2<T>,
            ['a, T] T3<'a, T>,
        );
    }
}
