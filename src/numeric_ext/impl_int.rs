use super::constants::{DAYS_PER_MONTH, DAYS_PER_YEAR, EB, GB, KB, MB, PB, TB};
use super::{ByteSizeExt, TimeDurationExt};
use chrono::Duration;

macro_rules! impl_numeric_int {
    ($t:ty) => {
        impl ByteSizeExt for $t {
            fn bytes(&self) -> i64 {
                *self as i64
            }
            fn kilobytes(&self) -> i64 {
                (*self as i64).saturating_mul(KB)
            }
            fn megabytes(&self) -> i64 {
                (*self as i64).saturating_mul(MB)
            }
            fn gigabytes(&self) -> i64 {
                (*self as i64).saturating_mul(GB)
            }
            fn terabytes(&self) -> i64 {
                (*self as i64).saturating_mul(TB)
            }
            fn petabytes(&self) -> i64 {
                (*self as i64).saturating_mul(PB)
            }
            fn exabytes(&self) -> i64 {
                (*self as i64).saturating_mul(EB)
            }
        }

        impl TimeDurationExt for $t {
            fn seconds(&self) -> Duration {
                Duration::seconds(*self as i64)
            }
            fn minutes(&self) -> Duration {
                Duration::minutes(*self as i64)
            }
            fn hours(&self) -> Duration {
                Duration::hours(*self as i64)
            }
            fn days(&self) -> Duration {
                Duration::days(*self as i64)
            }
            fn weeks(&self) -> Duration {
                Duration::weeks(*self as i64)
            }
            fn months(&self) -> Duration {
                Duration::days((*self as i64).saturating_mul(DAYS_PER_MONTH))
            }
            fn years(&self) -> Duration {
                Duration::days((*self as i64).saturating_mul(DAYS_PER_YEAR))
            }
        }
    };
}

impl_numeric_int!(i8);
impl_numeric_int!(i16);
impl_numeric_int!(i32);
impl_numeric_int!(i64);
impl_numeric_int!(isize);
impl_numeric_int!(u8);
impl_numeric_int!(u16);
impl_numeric_int!(u32);
impl_numeric_int!(u64);
impl_numeric_int!(usize);
