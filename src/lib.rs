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
/// Range core extensions (`overlaps`, `covers_range`, `sole_item`, `to_fs`).
pub mod range_ext;
/// Pathname core extensions (`existence`).
pub mod pathname_ext;
/// Wrapper for equality inquiries on strings (`StringInquirer`).
pub mod string_inquirer;
/// Wrapper for membership inquiries on arrays (`ArrayInquirer`).
pub mod array_inquirer;
/// Constant-time string comparison utilities (`SecurityUtils`).
pub mod security_utils;
/// Number formatting helpers (`NumberHelper`).
pub mod number_helper;
/// String-keyed map with indifferent `&str` / `String` access.
pub mod hash_with_indifferent_access;
/// Insertion-ordered options container (`OrderedOptions`).
pub mod ordered_options;
/// Sensitive parameter filtering (`ParameterFilter`).
pub mod parameter_filter;
/// Backtrace filtering and silencing (`BacktraceCleaner`).
pub mod backtrace_cleaner;
/// Thread-safe instrumentation pub/sub (`Notifications`).
pub mod notifications;
/// Cache store trait and in-memory store (`CacheStore`, `MemoryStore`).
pub mod cache;
/// Structured calendar duration with ISO 8601 serialization (`ActiveDuration`).
pub mod duration;
/// Atomic file write helper (`atomic_write`).
pub mod file_atomic;
/// Thread-safe error reporting hub (`ErrorReporter`).
pub mod error_reporter;
/// Lifecycle callback chains (`CallbackChain`).
pub mod callbacks;
/// Tagged logging stack (`TagStack`).
pub mod tagged_logging;
/// Monotonic benchmarking helpers (`measure`, `realtime`, `realtime_ms`).
pub mod benchmark;
/// Lazy load hook registry (`LazyLoadHooks`).
pub mod lazy_load_hooks;
/// Filesystem modification watcher (`FileUpdateChecker`).
pub mod file_update_checker;
/// Structured event reporter (`EventReporter`).
pub mod event_reporter;
/// Environment string wrapper (`EnvironmentInquirer`).
pub mod environment_inquirer;
/// Scoped execution context (`ExecutionContext`).
pub mod execution_context;
/// Deprecation warning tracker (`Deprecation`).
pub mod deprecation;

/// `blank?`/`present?`/`presence` traits.
pub use blank::{Blank, Present};
/// String extension trait.
pub use str_ext::StrExt;
/// Array extension trait.
pub use array_ext::ArrayExt;
/// Hash extension traits.
pub use hash_ext::{HashExt, HashOptionExt};
/// Numeric extension traits.
pub use numeric_ext::{
    ByteSizeExt, DurationExt, IntegerExt, NumericExt, RelativeTimeExt, TimeDurationExt,
};
/// Time and date extension traits.
pub use time_ext::{DateExt, TimeExt};
/// Enumerable extension trait.
pub use enumerable_ext::EnumerableExt;
/// Object extension trait.
pub use object_ext::ObjectExt;
/// Range extension trait and error type.
pub use range_ext::{RangeExt, SoleItemExpectedError};
/// Pathname extension trait.
pub use pathname_ext::PathnameExt;
/// String and array inquiry wrappers.
pub use string_inquirer::StringInquirer;
pub use array_inquirer::ArrayInquirer;
/// Indifferent-access hash and ordered options.
pub use hash_with_indifferent_access::HashWithIndifferentAccess;
pub use ordered_options::OrderedOptions;
/// Parameter filter, backtrace cleaner, notifications, cache, and duration.
pub use parameter_filter::ParameterFilter;
pub use backtrace_cleaner::BacktraceCleaner;
pub use notifications::{Event, Notifications, SubscriptionId};
pub use cache::{CacheStore, MemoryStore};
pub use duration::{ActiveDuration, ISO8601ParseError, parse_iso8601};
pub use file_atomic::atomic_write;
pub use error_reporter::{ErrorReport, ErrorReporter, ErrorSeverity, ErrorSubscriptionId};
pub use callbacks::CallbackChain;
pub use tagged_logging::TagStack;
pub use benchmark::{measure, realtime, realtime_ms};
pub use lazy_load_hooks::LazyLoadHooks;
pub use file_update_checker::FileUpdateChecker;
pub use event_reporter::{EventRecord, EventReporter, EventSubscriptionId};
pub use environment_inquirer::EnvironmentInquirer;
pub use execution_context::ExecutionContext;
pub use deprecation::Deprecation;
pub use object_ext::{to_query, to_query_with_namespace};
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
        ByteSizeExt, DurationExt, IntegerExt, NumericExt, RelativeTimeExt, TimeDurationExt,
    };
    /// Time and date extension traits.
    pub use crate::time_ext::{DateExt, TimeExt};
    /// Enumerable extension trait.
    pub use crate::enumerable_ext::EnumerableExt;
    /// Object extension trait.
    pub use crate::object_ext::ObjectExt;
    /// Range extension trait.
    pub use crate::range_ext::RangeExt;
    /// Pathname extension trait.
    pub use crate::pathname_ext::PathnameExt;
    /// String and array inquiry wrappers.
    pub use crate::string_inquirer::StringInquirer;
    pub use crate::array_inquirer::ArrayInquirer;
    /// Inflection trait.
    pub use crate::inflections::Inflector;
}
