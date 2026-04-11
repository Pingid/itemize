mod private {
    pub trait Sealed {}
}

pub trait SingleItem: private::Sealed {}

macro_rules! impl_single_item {
    ($($t:ty),+ $(,)?) => {$(
        impl $crate::single::private::Sealed for $t {}
        impl $crate::single::SingleItem for $t {}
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

impl<'a> private::Sealed for &'a str {}
impl<'a> SingleItem for &'a str {}

impl<'a, T: SingleItem> private::Sealed for &'a T {}
impl<'a, T: SingleItem> SingleItem for &'a T {}
