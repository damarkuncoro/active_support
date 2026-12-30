use super::constants::{
    DAYS_PER_MONTH, DAYS_PER_YEAR, EB, GB, KB, MB, NANOS_PER_SECOND, PB, SECONDS_PER_DAY,
    SECONDS_PER_HOUR, SECONDS_PER_MINUTE, SECONDS_PER_WEEK, TB,
};
use super::{ByteSizeExt, TimeDurationExt};
use chrono::Duration;

macro_rules! impl_numeric_float {
    ($t:ty) => {
        impl ByteSizeExt for $t {
            fn bytes(&self) -> i64 {
                *self as i64
            }
            fn kilobytes(&self) -> i64 {
                (*self * KB as $t) as i64
            }
            fn megabytes(&self) -> i64 {
                (*self * MB as $t) as i64
            }
            fn gigabytes(&self) -> i64 {
                (*self * GB as $t) as i64
            }
            fn terabytes(&self) -> i64 {
                (*self * TB as $t) as i64
            }
            fn petabytes(&self) -> i64 {
                (*self * PB as $t) as i64
            }
            fn exabytes(&self) -> i64 {
                (*self * EB as $t) as i64
            }
        }

        impl TimeDurationExt for $t {
            fn seconds(&self) -> Duration {
                Duration::nanoseconds((*self * NANOS_PER_SECOND as $t) as i64)
            }
            fn minutes(&self) -> Duration {
                Duration::nanoseconds(
                    (*self * SECONDS_PER_MINUTE as $t * NANOS_PER_SECOND as $t) as i64,
                )
            }
            fn hours(&self) -> Duration {
                Duration::nanoseconds(
                    (*self * SECONDS_PER_HOUR as $t * NANOS_PER_SECOND as $t) as i64,
                )
            }
            fn days(&self) -> Duration {
                Duration::nanoseconds(
                    (*self * SECONDS_PER_DAY as $t * NANOS_PER_SECOND as $t) as i64,
                )
            }
            fn weeks(&self) -> Duration {
                Duration::nanoseconds(
                    (*self * SECONDS_PER_WEEK as $t * NANOS_PER_SECOND as $t) as i64,
                )
            }
            fn months(&self) -> Duration {
                Duration::nanoseconds(
                    (*self * DAYS_PER_MONTH as $t * SECONDS_PER_DAY as $t * NANOS_PER_SECOND as $t)
                        as i64,
                )
            }
            fn years(&self) -> Duration {
                Duration::nanoseconds(
                    (*self * DAYS_PER_YEAR as $t * SECONDS_PER_DAY as $t * NANOS_PER_SECOND as $t)
                        as i64,
                )
            }
        }
    };
}

impl_numeric_float!(f32);
impl_numeric_float!(f64);
