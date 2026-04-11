use crate::macros;

/// Consume the input and flatten it into an iterator of `Item`, using an
/// external `Ctx` to resolve or transform each element.
///
/// Like [`ToItems`](crate::ToItems) but with access to a shared context
/// during iteration. Useful for ASTs or arena-backed structures where
/// values must be resolved through a lookup or allocator.
///
/// This trait has no blanket implementation for leaf types — you must
/// implement it for your own types to define how `Ctx` is used.
pub trait ToItemsWith<Item, Ctx> {
    fn to_items_with(self, ctx: &Ctx) -> impl Iterator<Item = Item>;
}

impl<T, Target, Ctx> ToItemsWith<Target, Ctx> for Option<T>
where
    T: ToItemsWith<Target, Ctx>,
{
    fn to_items_with(self, ctx: &Ctx) -> impl Iterator<Item = Target> {
        self.into_iter().flat_map(|item| item.to_items_with(ctx))
    }
}

impl<T, E, Target, Ctx> ToItemsWith<Target, Ctx> for Result<T, E>
where
    T: ToItemsWith<Target, Ctx>,
{
    fn to_items_with(self, ctx: &Ctx) -> impl Iterator<Item = Target> {
        self.into_iter().flat_map(|item| item.to_items_with(ctx))
    }
}

impl<T, Target, Ctx, const N: usize> ToItemsWith<Target, Ctx> for [T; N]
where
    T: ToItemsWith<Target, Ctx>,
{
    fn to_items_with(self, ctx: &Ctx) -> impl Iterator<Item = Target> {
        self.into_iter().flat_map(|item| item.to_items_with(ctx))
    }
}

impl<'a, T, Target: 'a, Ctx> ToItemsWith<Target, Ctx> for &'a [T]
where
    &'a T: ToItemsWith<Target, Ctx>,
{
    fn to_items_with(self, ctx: &Ctx) -> impl Iterator<Item = Target> {
        self.iter().flat_map(|item| item.to_items_with(ctx))
    }
}

impl<'a, T, Target: 'a, Ctx, const N: usize> ToItemsWith<Target, Ctx> for &'a [T; N]
where
    &'a T: ToItemsWith<Target, Ctx>,
{
    fn to_items_with(self, ctx: &Ctx) -> impl Iterator<Item = Target> {
        self.iter().flat_map(|item| item.to_items_with(ctx))
    }
}

macro_rules! impl_collection {
    ($collection:ty) => {
        impl<T, Target, Ctx> ToItemsWith<Target, Ctx> for $collection
        where
            T: ToItemsWith<Target, Ctx>,
        {
            fn to_items_with(self, ctx: &Ctx) -> impl Iterator<Item = Target> {
                self.into_iter().flat_map(|item| item.to_items_with(ctx))
            }
        }
    };
}
macros::impl_with_collections!(impl_collection);

macro_rules! impl_tuple {
    ([$($name:ident : $idx:tt),+]) => {
        impl<Target, Ctx, $($name),+> ToItemsWith<Target, Ctx> for ($($name,)+)
        where
            $($name: ToItemsWith<Target, Ctx>,)+
        {
            fn to_items_with(self, ctx: &Ctx) -> impl Iterator<Item = Target> {
                core::iter::empty()
                    $(.chain(self.$idx.to_items_with(ctx)))+
            }
        }
    };
}
macros::impl_with_tuples!(impl_tuple);
