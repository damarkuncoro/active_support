//! `ActiveSupport::ErrorReporter` port.

mod error_reporter_struct;

pub use error_reporter_struct::{
    DEFAULT_SOURCE, ErrorReport, ErrorReporter, ErrorSeverity, ErrorSubscriptionId,
};
