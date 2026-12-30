use chrono::{DateTime, Duration, Utc};
use super::{DurationExt, NumericExt};

macro_rules! impl_numeric_float {
    ($t:ty) => {
        impl NumericExt for $t {
            fn bytes(&self) -> i64 { *self as i64 }
            fn kilobytes(&self) -> i64 { (*self * 1024.0) as i64 }
            fn megabytes(&self) -> i64 { (*self * 1024.0 * 1024.0) as i64 }
            fn gigabytes(&self) -> i64 { (*self * 1024.0 * 1024.0 * 1024.0) as i64 }
            fn terabytes(&self) -> i64 { (*self * 1024.0 * 1024.0 * 1024.0 * 1024.0) as i64 }
            fn petabytes(&self) -> i64 { (*self * 1024.0 * 1024.0 * 1024.0 * 1024.0 * 1024.0) as i64 }
            fn exabytes(&self) -> i64 { (*self * 1024.0 * 1024.0 * 1024.0 * 1024.0 * 1024.0 * 1024.0) as i64 }

            fn seconds(&self) -> Duration { Duration::nanoseconds((*self * 1_000_000_000.0) as i64) }
            fn minutes(&self) -> Duration { Duration::nanoseconds((*self * 60.0 * 1_000_000_000.0) as i64) }
            fn hours(&self) -> Duration { Duration::nanoseconds((*self * 3600.0 * 1_000_000_000.0) as i64) }
            fn days(&self) -> Duration { Duration::nanoseconds((*self * 86400.0 * 1_000_000_000.0) as i64) }
            fn weeks(&self) -> Duration { Duration::nanoseconds((*self * 604800.0 * 1_000_000_000.0) as i64) }
            fn months(&self) -> Duration { Duration::nanoseconds((*self * 30.0 * 86400.0 * 1_000_000_000.0) as i64) }
            fn years(&self) -> Duration { Duration::nanoseconds((*self * 365.0 * 86400.0 * 1_000_000_000.0) as i64) }

            fn ago(&self) -> DateTime<Utc> { (Duration::nanoseconds((*self * 1_000_000_000.0) as i64)).ago() }
            fn since(&self, base: DateTime<Utc>) -> DateTime<Utc> { base + Duration::nanoseconds((*self * 1_000_000_000.0) as i64) }
            fn until(&self, base: DateTime<Utc>) -> DateTime<Utc> { base - Duration::nanoseconds((*self * 1_000_000_000.0) as i64) }
        }
    };
}

impl_numeric_float!(f32);
impl_numeric_float!(f64);
