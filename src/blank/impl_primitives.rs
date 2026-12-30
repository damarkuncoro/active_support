use super::Blank;

macro_rules! impl_blank_never {
    ($($t:ty),*) => {
        $(impl Blank for $t { fn is_blank(&self) -> bool { false } })*
    };
}

impl_blank_never!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64, char
);
