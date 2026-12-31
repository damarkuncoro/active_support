pub(crate) trait SaturatingToI64 {
    fn saturating_to_i64(self) -> i64;
}

macro_rules! impl_signed_saturating_to_i64 {
    ($($t:ty),* $(,)?) => {
        $(
            impl SaturatingToI64 for $t {
                fn saturating_to_i64(self) -> i64 {
                    i64::try_from(self).unwrap_or(if self < 0 { i64::MIN } else { i64::MAX })
                }
            }
        )*
    };
}

macro_rules! impl_unsigned_saturating_to_i64 {
    ($($t:ty),* $(,)?) => {
        $(
            impl SaturatingToI64 for $t {
                fn saturating_to_i64(self) -> i64 {
                    i64::try_from(self).unwrap_or(i64::MAX)
                }
            }
        )*
    };
}

impl_signed_saturating_to_i64!(i8, i16, i32, i64, i128, isize);
impl_unsigned_saturating_to_i64!(u8, u16, u32, u64, u128, usize);

/// Convert an integer to `i64`, clamping values outside its range.
pub(crate) fn to_i64_saturating<T: SaturatingToI64>(value: T) -> i64 {
    value.saturating_to_i64()
}
