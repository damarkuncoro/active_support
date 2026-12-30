use super::{ByteSizeExt, RelativeTimeExt, TimeDurationExt};

/// Numeric core extensions from ActiveSupport (composite of byte, duration, and relative time traits).
pub trait NumericExt: ByteSizeExt + TimeDurationExt + RelativeTimeExt {}

impl<T: ByteSizeExt + TimeDurationExt + RelativeTimeExt> NumericExt for T {}
