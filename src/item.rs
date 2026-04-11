mod private {
    pub trait Sealed {}
}

/// Marker trait identifying types that represent a single, indivisible item.
///
/// Implemented for primitives (`i32`, `f64`, `bool`, `char`, etc.), `String`,
/// `&str`, and references to `SingleItem` types. This trait is sealed and
/// cannot be implemented outside this crate.
pub trait SingleItem: private::Sealed {}

macro_rules! impl_single_item {
    ($($t:ty),+ $(,)?) => {$(
        impl private::Sealed for $t {}
        impl SingleItem for $t {}
    )+};
}

impl_single_item!(
    alloc::string::String,
    i32,
    f32,
    f64,
    bool,
    char,
    usize,
    isize,
    u8,
    i8,
    u16,
    i16,
    u32,
    u64,
    i64,
    u128,
    i128
);

impl private::Sealed for &str {}
impl SingleItem for &str {}

impl<T: SingleItem> private::Sealed for &T {}
impl<T: SingleItem> SingleItem for &T {}
