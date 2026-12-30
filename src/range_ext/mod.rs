//! Range core extensions from ActiveSupport (`core_ext/range`).

mod covers_range;
mod overlaps;
mod range_ext_trait;
mod sole_error;
mod to_fs;

pub use covers_range::{covers_range, covers_range_inclusive};
pub use overlaps::{overlaps, overlaps_inclusive};
pub use range_ext_trait::RangeExt;
pub use sole_error::SoleItemExpectedError;
pub use to_fs::{to_fs_range, to_fs_range_inclusive};
