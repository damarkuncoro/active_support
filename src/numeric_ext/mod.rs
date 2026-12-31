//! Numeric core extensions from ActiveSupport.

mod byte_size_ext_trait;
mod constants;
mod duration_ext_trait;
mod duration_with_bound;
mod impl_float;
mod impl_int;
mod impl_integer_ext;
mod integer_ext_trait;
mod numeric_ext_trait;
mod relative_time_ext_trait;
mod time_duration_ext_trait;
mod to_i64_saturating;

pub use byte_size_ext_trait::ByteSizeExt;
pub use duration_ext_trait::DurationExt;
pub(crate) use duration_with_bound::duration_with_bound;
pub use integer_ext_trait::IntegerExt;
pub use numeric_ext_trait::NumericExt;
pub use relative_time_ext_trait::RelativeTimeExt;
pub use time_duration_ext_trait::TimeDurationExt;
pub(crate) use to_i64_saturating::to_i64_saturating;
