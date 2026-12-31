use std::ops::RangeInclusive;

/// Return `true` if two inclusive ranges (`start..=end`) overlap.
///
/// Mirrors `Range#overlap?` / `Range#overlaps?` from ActiveSupport.
pub fn overlaps_inclusive<T: PartialOrd>(a: &RangeInclusive<T>, b: &RangeInclusive<T>) -> bool {
    if a.start() > a.end() || b.start() > b.end() {
        return false;
    }
    a.start() <= b.end() && b.start() <= a.end()
}
