use super::constants::{DAYS_PER_MONTH, DAYS_PER_YEAR, EB, GB, KB, MB, PB, TB};
use super::{ByteSizeExt, TimeDurationExt};
use super::{duration_with_bound, to_i64_saturating};
use chrono::Duration;

macro_rules! impl_numeric_int {
    ($t:ty) => {
        impl ByteSizeExt for $t {
            fn bytes(&self) -> i64 {
                to_i64_saturating(*self)
            }
            fn kilobytes(&self) -> i64 {
                to_i64_saturating(*self).saturating_mul(KB)
            }
            fn megabytes(&self) -> i64 {
                to_i64_saturating(*self).saturating_mul(MB)
            }
            fn gigabytes(&self) -> i64 {
                to_i64_saturating(*self).saturating_mul(GB)
            }
            fn terabytes(&self) -> i64 {
                to_i64_saturating(*self).saturating_mul(TB)
            }
            fn petabytes(&self) -> i64 {
                to_i64_saturating(*self).saturating_mul(PB)
            }
            fn exabytes(&self) -> i64 {
                to_i64_saturating(*self).saturating_mul(EB)
            }
        }

        impl TimeDurationExt for $t {
            fn seconds(&self) -> Duration {
                duration_with_bound(to_i64_saturating(*self), Duration::try_seconds)
            }
            fn minutes(&self) -> Duration {
                duration_with_bound(to_i64_saturating(*self), Duration::try_minutes)
            }
            fn hours(&self) -> Duration {
                duration_with_bound(to_i64_saturating(*self), Duration::try_hours)
            }
            fn days(&self) -> Duration {
                duration_with_bound(to_i64_saturating(*self), Duration::try_days)
            }
            fn weeks(&self) -> Duration {
                duration_with_bound(to_i64_saturating(*self), Duration::try_weeks)
            }
            fn months(&self) -> Duration {
                let days = to_i64_saturating(*self).saturating_mul(DAYS_PER_MONTH);
                duration_with_bound(days, Duration::try_days)
            }
            fn years(&self) -> Duration {
                let days = to_i64_saturating(*self).saturating_mul(DAYS_PER_YEAR);
                duration_with_bound(days, Duration::try_days)
            }
        }
    };
}

impl_numeric_int!(i8);
impl_numeric_int!(i16);
impl_numeric_int!(i32);
impl_numeric_int!(i64);
impl_numeric_int!(i128);
impl_numeric_int!(isize);
impl_numeric_int!(u8);
impl_numeric_int!(u16);
impl_numeric_int!(u32);
impl_numeric_int!(u64);
impl_numeric_int!(u128);
impl_numeric_int!(usize);
