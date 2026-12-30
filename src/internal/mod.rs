//! Internal shared helpers across crate modules.

mod capitalize;
mod normalize_from_index;
mod normalize_to_index;

pub(crate) use capitalize::capitalize;
pub(crate) use normalize_from_index::normalize_from_index;
pub(crate) use normalize_to_index::normalize_to_index;
