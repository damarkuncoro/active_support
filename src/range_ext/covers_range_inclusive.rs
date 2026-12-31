use std::ops::RangeInclusive;

/// Return `true` if `outer` (`start..=end`) completely covers `inner`.
///
/// Mirrors `Range#include?(other_range)` / `Range#cover?` from ActiveSupport.
pub fn covers_range_inclusive<T: PartialOrd>(
    outer: &RangeInclusive<T>,
    inner: &RangeInclusive<T>,
) -> bool {
    if inner.start() > inner.end() {
        return false;
    }
    outer.start() <= inner.start() && inner.end() <= outer.end()
}
