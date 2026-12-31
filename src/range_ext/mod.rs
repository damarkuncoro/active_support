//! Range core extensions from ActiveSupport (`core_ext/range`).

mod covers_range;
mod covers_range_inclusive;
mod overlaps;
mod overlaps_inclusive;
mod range_ext_trait;
mod sole_error;
mod to_fs;
mod to_fs_range_inclusive;

pub use covers_range::covers_range;
pub use covers_range_inclusive::covers_range_inclusive;
pub use overlaps::overlaps;
pub use overlaps_inclusive::overlaps_inclusive;
pub use range_ext_trait::RangeExt;
pub use sole_error::SoleItemExpectedError;
pub use to_fs::to_fs_range;
pub use to_fs_range_inclusive::to_fs_range_inclusive;
