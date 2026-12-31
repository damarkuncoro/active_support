use std::ops::{Add, Sub};

use chrono::{DateTime, Duration, Utc};

use super::constants::{
    SECONDS_PER_DAY, SECONDS_PER_HOUR, SECONDS_PER_MINUTE, SECONDS_PER_MONTH, SECONDS_PER_WEEK,
    SECONDS_PER_YEAR,
};
use super::{ISO8601ParseError, parse_iso8601, to_iso8601};

/// Structured duration retaining calendar parts (`years`, `months`, `weeks`, `days`,
/// `hours`, `minutes`, `seconds`), mirroring `ActiveSupport::Duration`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ActiveDuration {
    /// Year component.
    pub years: i64,
    /// Month component.
    pub months: i64,
    /// Week component.
    pub weeks: i64,
    /// Day component.
    pub days: i64,
    /// Hour component.
    pub hours: i64,
    /// Minute component.
    pub minutes: i64,
    /// Second component.
    pub seconds: i64,
}

impl ActiveDuration {
    /// Construct a duration of `n` seconds.
    pub fn seconds(n: i64) -> Self {
        Self {
            seconds: n,
            ..Self::default()
        }
    }
    /// Construct a duration of `n` minutes.
    pub fn minutes(n: i64) -> Self {
        Self {
            minutes: n,
            ..Self::default()
        }
    }
    /// Construct a duration of `n` hours.
    pub fn hours(n: i64) -> Self {
        Self {
            hours: n,
            ..Self::default()
        }
    }
    /// Construct a duration of `n` days.
    pub fn days(n: i64) -> Self {
        Self {
            days: n,
            ..Self::default()
        }
    }
    /// Construct a duration of `n` weeks.
    pub fn weeks(n: i64) -> Self {
        Self {
            weeks: n,
            ..Self::default()
        }
    }
    /// Construct a duration of `n` months.
    pub fn months(n: i64) -> Self {
        Self {
            months: n,
            ..Self::default()
        }
    }
    /// Construct a duration of `n` years.
    pub fn years(n: i64) -> Self {
        Self {
            years: n,
            ..Self::default()
        }
    }

    /// Parse an ISO 8601 duration string into an `ActiveDuration`.
    pub fn parse(input: &str) -> Result<Self, ISO8601ParseError> {
        parse_iso8601(input)
    }

    /// Total duration expressed in seconds (using Gregorian averages for months/years).
    pub fn in_seconds(&self) -> i64 {
        [
            (self.years, SECONDS_PER_YEAR),
            (self.months, SECONDS_PER_MONTH),
            (self.weeks, SECONDS_PER_WEEK),
            (self.days, SECONDS_PER_DAY),
            (self.hours, SECONDS_PER_HOUR),
            (self.minutes, SECONDS_PER_MINUTE),
        ]
        .into_iter()
        .fold(self.seconds, |total, (value, scale)| {
            total.saturating_add(value.saturating_mul(scale))
        })
    }

    /// Total duration expressed in fractional minutes.
    pub fn in_minutes(&self) -> f64 {
        self.in_seconds() as f64 / SECONDS_PER_MINUTE as f64
    }

    /// Total duration expressed in fractional hours.
    pub fn in_hours(&self) -> f64 {
        self.in_seconds() as f64 / SECONDS_PER_HOUR as f64
    }

    /// Total duration expressed in fractional days.
    pub fn in_days(&self) -> f64 {
        self.in_seconds() as f64 / SECONDS_PER_DAY as f64
    }

    /// Serialize to an ISO 8601 duration string.
    pub fn iso8601(&self) -> String {
        to_iso8601(self)
    }

    /// Convert to a `chrono::Duration`.
    pub fn to_chrono(&self) -> Duration {
        let seconds = self.in_seconds();
        Duration::try_seconds(seconds).unwrap_or(if seconds < 0 {
            Duration::MIN
        } else {
            Duration::MAX
        })
    }

    /// Timestamp `self` before now (UTC).
    pub fn ago(&self) -> DateTime<Utc> {
        let now = Utc::now();
        now.checked_sub_signed(self.to_chrono()).unwrap_or(now)
    }

    /// Timestamp `self` after `reference`.
    pub fn since(&self, reference: DateTime<Utc>) -> DateTime<Utc> {
        reference
            .checked_add_signed(self.to_chrono())
            .unwrap_or(reference)
    }

    /// Timestamp `self` before `reference`.
    pub fn until(&self, reference: DateTime<Utc>) -> DateTime<Utc> {
        reference
            .checked_sub_signed(self.to_chrono())
            .unwrap_or(reference)
    }
}

impl Add for ActiveDuration {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            years: self.years.saturating_add(rhs.years),
            months: self.months.saturating_add(rhs.months),
            weeks: self.weeks.saturating_add(rhs.weeks),
            days: self.days.saturating_add(rhs.days),
            hours: self.hours.saturating_add(rhs.hours),
            minutes: self.minutes.saturating_add(rhs.minutes),
            seconds: self.seconds.saturating_add(rhs.seconds),
        }
    }
}

impl Sub for ActiveDuration {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            years: self.years.saturating_sub(rhs.years),
            months: self.months.saturating_sub(rhs.months),
            weeks: self.weeks.saturating_sub(rhs.weeks),
            days: self.days.saturating_sub(rhs.days),
            hours: self.hours.saturating_sub(rhs.hours),
            minutes: self.minutes.saturating_sub(rhs.minutes),
            seconds: self.seconds.saturating_sub(rhs.seconds),
        }
    }
}
