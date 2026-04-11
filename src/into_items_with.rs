use crate::macros;

pub trait IntoItemsWith<Item, Ctx> {
    fn into_items_with(self, ctx: &Ctx) -> impl Iterator<Item = Item>;
}

impl<T, Target, Ctx> IntoItemsWith<Target, Ctx> for Option<T>
where
    T: IntoItemsWith<Target, Ctx>,
{
    fn into_items_with(self, ctx: &Ctx) -> impl Iterator<Item = Target> {
        self.into_iter().flat_map(|item| item.into_items_with(ctx))
    }
}

impl<T, E, Target, Ctx> IntoItemsWith<Target, Ctx> for Result<T, E>
where
    T: IntoItemsWith<Target, Ctx>,
{
    fn into_items_with(self, ctx: &Ctx) -> impl Iterator<Item = Target> {
        self.into_iter().flat_map(|item| item.into_items_with(ctx))
    }
}

impl<T, Target, Ctx, const N: usize> IntoItemsWith<Target, Ctx> for [T; N]
where
    T: IntoItemsWith<Target, Ctx>,
{
    fn into_items_with(self, ctx: &Ctx) -> impl Iterator<Item = Target> {
        self.into_iter().flat_map(|item| item.into_items_with(ctx))
    }
}

impl<'a, T, Target: 'a, Ctx> IntoItemsWith<Target, Ctx> for &'a [T]
where
    &'a T: IntoItemsWith<Target, Ctx>,
{
    fn into_items_with(self, ctx: &Ctx) -> impl Iterator<Item = Target> {
        self.iter().flat_map(|item| item.into_items_with(ctx))
    }
}

impl<'a, T, Target: 'a, Ctx, const N: usize> IntoItemsWith<Target, Ctx> for &'a [T; N]
where
    &'a T: IntoItemsWith<Target, Ctx>,
{
    fn into_items_with(self, ctx: &Ctx) -> impl Iterator<Item = Target> {
        self.iter().flat_map(|item| item.into_items_with(ctx))
    }
}

macro_rules! impl_collection {
    (() $collection:ty) => {
        impl<T, Target, Ctx> IntoItemsWith<Target, Ctx> for $collection
        where
            T: IntoItemsWith<Target, Ctx>,
        {
            fn into_items_with(self, ctx: &Ctx) -> impl Iterator<Item = Target> {
                self.into_iter().flat_map(|item| item.into_items_with(ctx))
            }
        }
    };
}
macros::impl_with_collections!(impl_collection!());

macro_rules! impl_tuple {
    (() [$($name:ident : $idx:tt),+ ]) => {
        impl<Target, Ctx, $($name),+> IntoItemsWith<Target, Ctx> for ($($name,)+)
        where
            $($name: IntoItemsWith<Target, Ctx>,)+
        {
            fn into_items_with(self, ctx: &Ctx) -> impl Iterator<Item = Target> {
                core::iter::empty()
                    $(.chain(self.$idx.into_items_with(ctx)))+
            }
        }
    };
}
macros::impl_with_tuples!(impl_tuple!());

#[macro_export]
macro_rules! impl_into_items_with {
    ( [$($gen:tt)*] $t:ty $(, $($rest:tt)*)? ) => {
        impl<$($gen)*, Ctx> $crate::IntoItemsWith<$t, Ctx> for $t {
            fn into_items_with(self, _ctx: &Ctx) -> impl Iterator<Item = $t> {
                core::iter::once(self)
            }
        }
        $( $crate::impl_into_items_with!($($rest)*); )?
    };
    ( $t:ty $(, $($rest:tt)*)? ) => {
        impl<Ctx> $crate::IntoItemsWith<$t, Ctx> for $t {
            fn into_items_with(self, _ctx: &Ctx) -> impl Iterator<Item = $t> {
                core::iter::once(self)
            }
        }
        $( $crate::impl_into_items_with!($($rest)*); )?
    };
    () => {};
}
