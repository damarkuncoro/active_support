use super::IntegerExt;

fn ordinal_suffix_u128(abs: u128) -> &'static str {
    if (11..=13).contains(&(abs % 100)) {
        "th"
    } else {
        match abs % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        }
    }
}

macro_rules! impl_integer_ext_signed {
    ($t:ty) => {
        impl IntegerExt for $t {
            fn is_multiple_of(&self, other: Self) -> bool {
                if other == 0 {
                    *self == 0
                } else {
                    self.checked_rem(other).is_some_and(|r| r == 0)
                }
            }

            fn ordinal(&self) -> &'static str {
                ordinal_suffix_u128(self.unsigned_abs() as u128)
            }

            fn ordinalize(&self) -> String {
                format!("{}{}", self, self.ordinal())
            }
        }
    };
}

macro_rules! impl_integer_ext_unsigned {
    ($t:ty) => {
        impl IntegerExt for $t {
            fn is_multiple_of(&self, other: Self) -> bool {
                if other == 0 {
                    *self == 0
                } else {
                    *self % other == 0
                }
            }

            fn ordinal(&self) -> &'static str {
                ordinal_suffix_u128(*self as u128)
            }

            fn ordinalize(&self) -> String {
                format!("{}{}", self, self.ordinal())
            }
        }
    };
}

impl_integer_ext_signed!(i8);
impl_integer_ext_signed!(i16);
impl_integer_ext_signed!(i32);
impl_integer_ext_signed!(i64);
impl_integer_ext_signed!(i128);
impl_integer_ext_signed!(isize);

impl_integer_ext_unsigned!(u8);
impl_integer_ext_unsigned!(u16);
impl_integer_ext_unsigned!(u32);
impl_integer_ext_unsigned!(u64);
impl_integer_ext_unsigned!(u128);
impl_integer_ext_unsigned!(usize);
