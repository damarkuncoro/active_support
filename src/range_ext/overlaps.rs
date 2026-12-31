use std::ops::Range;

/// Return `true` if two half-open ranges (`start..end`) overlap.
///
/// Mirrors `Range#overlap?` / `Range#overlaps?` from ActiveSupport.
pub fn overlaps<T: PartialOrd>(a: &Range<T>, b: &Range<T>) -> bool {
    if a.start >= a.end || b.start >= b.end {
        return false;
    }
    a.start < b.end && b.start < a.end
}
