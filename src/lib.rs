//! `active_support`: a Rust port of Ruby on Rails' ActiveSupport core extensions.
//!
//! ActiveSupport adds convenience methods to core classes. In Rust we cannot
//! monkey-patch, so this crate provides extension traits instead. Bring them
//! into scope with the prelude:
//!
//! ```rust
//! use active_support::prelude::*;
//! ```
//!
//! or import individual traits:
//!
//! ```rust
//! use active_support::StrExt;
//! ```

mod internal;

/// Blank/present helpers (`blank?`, `present?`, `presence`).
pub mod blank;
/// String core extensions (`squish`, `truncate`, `indent`, ...).
pub mod str_ext;
/// Inflection helpers (pluralize, camelize, underscore, ...).
pub mod inflections;
/// Array core extensions.
pub mod array_ext;
/// Hash core extensions and deep merge helpers.
pub mod hash_ext;
/// Numeric core extensions (byte/time units, ago/since/until).
pub mod numeric_ext;
/// Time and date core extensions.
pub mod time_ext;
/// Enumerable core extensions.
pub mod enumerable_ext;
/// Object-level helpers.
pub mod object_ext;

/// `blank?`/`present?`/`presence` traits.
pub use blank::{Blank, Present};
/// String extension trait.
pub use str_ext::StrExt;
/// Array extension trait.
pub use array_ext::ArrayExt;
/// Hash extension traits.
pub use hash_ext::{HashExt, HashOptionExt};
/// Numeric extension traits.
pub use numeric_ext::{ByteSizeExt, DurationExt, NumericExt, RelativeTimeExt, TimeDurationExt};
/// Time and date extension traits.
pub use time_ext::{DateExt, TimeExt};
/// Enumerable extension trait.
pub use enumerable_ext::EnumerableExt;
/// Object extension trait.
pub use object_ext::ObjectExt;
/// Inflection trait.
pub use inflections::Inflector;

/// Convenience re-exports of the most commonly used traits.
pub mod prelude {
    /// `blank?`/`present?`/`presence` traits.
    pub use crate::blank::{Blank, Present};
    /// String extension trait.
    pub use crate::str_ext::StrExt;
    /// Array extension trait.
    pub use crate::array_ext::ArrayExt;
    /// Hash extension trait.
    pub use crate::hash_ext::HashExt;
    /// Numeric extension traits.
    pub use crate::numeric_ext::{
        ByteSizeExt, DurationExt, NumericExt, RelativeTimeExt, TimeDurationExt,
    };
    /// Time and date extension traits.
    pub use crate::time_ext::{DateExt, TimeExt};
    /// Enumerable extension trait.
    pub use crate::enumerable_ext::EnumerableExt;
    /// Object extension trait.
    pub use crate::object_ext::ObjectExt;
    /// Inflection trait.
    pub use crate::inflections::Inflector;
}
