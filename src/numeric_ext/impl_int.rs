use chrono::{DateTime, Duration, Utc};
use super::{DurationExt, NumericExt};

macro_rules! impl_numeric_int {
    ($t:ty) => {
        impl NumericExt for $t {
            fn bytes(&self) -> i64 { *self as i64 }
            fn kilobytes(&self) -> i64 { *self as i64 * 1024 }
            fn megabytes(&self) -> i64 { *self as i64 * 1024 * 1024 }
            fn gigabytes(&self) -> i64 { *self as i64 * 1024 * 1024 * 1024 }
            fn terabytes(&self) -> i64 { (*self as i64).saturating_mul(1024 * 1024 * 1024 * 1024) }
            fn petabytes(&self) -> i64 { (*self as i64).saturating_mul(1024 * 1024 * 1024 * 1024 * 1024) }
            fn exabytes(&self) -> i64 { (*self as i64).saturating_mul(1_152_921_504_606_846_976) }

            fn seconds(&self) -> Duration { Duration::seconds(*self as i64) }
            fn minutes(&self) -> Duration { Duration::minutes(*self as i64) }
            fn hours(&self) -> Duration { Duration::hours(*self as i64) }
            fn days(&self) -> Duration { Duration::days(*self as i64) }
            fn weeks(&self) -> Duration { Duration::weeks(*self as i64) }
            fn months(&self) -> Duration { Duration::days(*self as i64 * 30) }
            fn years(&self) -> Duration { Duration::days(*self as i64 * 365) }

            fn ago(&self) -> DateTime<Utc> { (Duration::seconds(*self as i64)).ago() }
            fn since(&self, base: DateTime<Utc>) -> DateTime<Utc> { base + Duration::seconds(*self as i64) }
            fn until(&self, base: DateTime<Utc>) -> DateTime<Utc> { base - Duration::seconds(*self as i64) }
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
