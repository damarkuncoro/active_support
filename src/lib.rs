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

/// Array core extensions.
pub mod array_ext;
/// Wrapper for membership inquiries on arrays (`ArrayInquirer`).
pub mod array_inquirer;
/// Backtrace filtering and silencing (`BacktraceCleaner`).
pub mod backtrace_cleaner;
/// Monotonic benchmarking helpers (`measure`, `realtime`, `realtime_ms`).
pub mod benchmark;
/// Blank/present helpers (`blank?`, `present?`, `presence`).
pub mod blank;
/// Cache store trait and in-memory store (`CacheStore`, `MemoryStore`).
pub mod cache;
/// Lifecycle callback chains (`CallbackChain`).
pub mod callbacks;
/// Deprecation warning tracker (`Deprecation`).
pub mod deprecation;
/// Structured calendar duration with ISO 8601 serialization (`ActiveDuration`).
pub mod duration;
/// Enumerable core extensions.
pub mod enumerable_ext;
/// Environment string wrapper (`EnvironmentInquirer`).
pub mod environment_inquirer;
/// HTML and JSON escaping helpers (`html_escape`, `json_escape`).
pub mod erb_util;
/// Thread-safe error reporting hub (`ErrorReporter`).
pub mod error_reporter;
/// Structured event reporter (`EventReporter`).
pub mod event_reporter;
/// Scoped execution context (`ExecutionContext`).
pub mod execution_context;
/// Atomic file write helper (`atomic_write`).
pub mod file_atomic;
/// Filesystem modification watcher (`FileUpdateChecker`).
pub mod file_update_checker;
/// Hash core extensions and deep merge helpers.
pub mod hash_ext;
/// String-keyed map with indifferent `&str` / `String` access.
pub mod hash_with_indifferent_access;
/// Inflection helpers (pluralize, camelize, underscore, ...).
pub mod inflections;
/// Lazy load hook registry (`LazyLoadHooks`).
pub mod lazy_load_hooks;
#[cfg(feature = "crypto")]
mod message_common;
#[cfg(feature = "crypto")]
/// Message encryption helper (`MessageEncryptor`).
pub mod message_encryptor;
#[cfg(feature = "crypto")]
/// Message signing helper (`MessageVerifier`).
pub mod message_verifier;
/// Thread-safe instrumentation pub/sub (`Notifications`).
pub mod notifications;
/// Number formatting helpers (`NumberHelper`).
pub mod number_helper;
/// Numeric core extensions (byte/time units, ago/since/until).
pub mod numeric_ext;
/// Object-level helpers.
pub mod object_ext;
/// Insertion-ordered options container (`OrderedOptions`).
pub mod ordered_options;
/// Sensitive parameter filtering (`ParameterFilter`).
pub mod parameter_filter;
/// Pathname core extensions (`existence`).
pub mod pathname_ext;
/// Range core extensions (`overlaps`, `covers_range`, `sole_item`, `to_fs`).
pub mod range_ext;
/// Rescuable handler registry (`Rescuable`).
pub mod rescuable;
/// Constant-time string comparison utilities (`SecurityUtils`).
pub mod security_utils;
/// String core extensions (`squish`, `truncate`, `indent`, ...).
pub mod str_ext;
/// Wrapper for equality inquiries on strings (`StringInquirer`).
pub mod string_inquirer;
/// Tagged logging stack (`TagStack`).
pub mod tagged_logging;
/// Time and date core extensions.
pub mod time_ext;

/// Array extension trait.
pub use array_ext::ArrayExt;
pub use array_inquirer::ArrayInquirer;
pub use backtrace_cleaner::BacktraceCleaner;
pub use benchmark::{measure, realtime, realtime_ms};
/// `blank?`/`present?`/`presence` traits.
pub use blank::{Blank, Present};
pub use cache::{CacheStore, MemoryStore};
pub use callbacks::CallbackChain;
pub use deprecation::Deprecation;
pub use duration::{ActiveDuration, ISO8601ParseError, parse_iso8601};
/// Enumerable extension trait.
pub use enumerable_ext::EnumerableExt;
pub use environment_inquirer::EnvironmentInquirer;
pub use erb_util::{h, html_escape, html_escape_once, j, json_escape};
pub use error_reporter::{ErrorReport, ErrorReporter, ErrorSeverity, ErrorSubscriptionId};
pub use event_reporter::{EventRecord, EventReporter, EventSubscriptionId};
pub use execution_context::ExecutionContext;
pub use file_atomic::atomic_write;
pub use file_update_checker::FileUpdateChecker;
/// Hash extension traits.
pub use hash_ext::{HashExt, HashOptionExt};
/// Indifferent-access hash and ordered options.
pub use hash_with_indifferent_access::HashWithIndifferentAccess;
/// Inflection trait.
pub use inflections::Inflector;
pub use lazy_load_hooks::LazyLoadHooks;
#[cfg(feature = "crypto")]
pub use message_common::MessageError;
#[cfg(feature = "crypto")]
pub use message_encryptor::MessageEncryptor;
#[cfg(feature = "crypto")]
pub use message_verifier::MessageVerifier;
pub use notifications::{Event, Notifications, SubscriptionId};
/// Numeric extension traits.
pub use numeric_ext::{
    ByteSizeExt, DurationExt, IntegerExt, NumericExt, RelativeTimeExt, TimeDurationExt,
};
/// Object extension trait.
pub use object_ext::ObjectExt;
pub use object_ext::{to_query, to_query_with_namespace};
pub use ordered_options::OrderedOptions;
/// Parameter filter, backtrace cleaner, notifications, cache, and duration.
pub use parameter_filter::ParameterFilter;
/// Pathname extension trait.
pub use pathname_ext::PathnameExt;
/// Range extension trait and error type.
pub use range_ext::{RangeExt, SoleItemExpectedError};
pub use rescuable::Rescuable;
/// String extension trait.
pub use str_ext::StrExt;
/// String and array inquiry wrappers.
pub use string_inquirer::StringInquirer;
pub use tagged_logging::TagStack;
/// Time and date extension traits.
pub use time_ext::{DateExt, TimeExt};

/// Convenience re-exports of the most commonly used traits.
pub mod prelude {
    /// Array extension trait.
    pub use crate::array_ext::ArrayExt;
    pub use crate::array_inquirer::ArrayInquirer;
    /// `blank?`/`present?`/`presence` traits.
    pub use crate::blank::{Blank, Present};
    /// Enumerable extension trait.
    pub use crate::enumerable_ext::EnumerableExt;
    /// Hash extension trait.
    pub use crate::hash_ext::HashExt;
    /// Inflection trait.
    pub use crate::inflections::Inflector;
    /// Numeric extension traits.
    pub use crate::numeric_ext::{
        ByteSizeExt, DurationExt, IntegerExt, NumericExt, RelativeTimeExt, TimeDurationExt,
    };
    /// Object extension trait.
    pub use crate::object_ext::ObjectExt;
    /// Pathname extension trait.
    pub use crate::pathname_ext::PathnameExt;
    /// Range extension trait.
    pub use crate::range_ext::RangeExt;
    /// String extension trait.
    pub use crate::str_ext::StrExt;
    /// String and array inquiry wrappers.
    pub use crate::string_inquirer::StringInquirer;
    /// Time and date extension traits.
    pub use crate::time_ext::{DateExt, TimeExt};
}
