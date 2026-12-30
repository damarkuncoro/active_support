//! Structured `ActiveSupport::Duration` with calendar parts and ISO 8601 formatting.

mod active_duration;
mod constants;
mod iso8601;
mod iso8601_parser;

pub use active_duration::ActiveDuration;
pub use constants::{
    SECONDS_PER_DAY, SECONDS_PER_HOUR, SECONDS_PER_MINUTE, SECONDS_PER_MONTH, SECONDS_PER_WEEK,
    SECONDS_PER_YEAR,
};
pub use iso8601::to_iso8601;
pub use iso8601_parser::{ISO8601ParseError, parse_iso8601};
