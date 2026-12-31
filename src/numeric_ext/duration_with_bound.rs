use chrono::Duration;

/// Construct a duration, clamping values outside Chrono's supported range.
pub(crate) fn duration_with_bound(
    value: i64,
    constructor: fn(i64) -> Option<Duration>,
) -> Duration {
    constructor(value).unwrap_or(if value < 0 {
        Duration::MIN
    } else {
        Duration::MAX
    })
}
