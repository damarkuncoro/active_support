//! Pathname core extensions from ActiveSupport (`core_ext/pathname`).

mod existence;
mod pathname_ext_trait;

pub use existence::existence;
pub use pathname_ext_trait::PathnameExt;
