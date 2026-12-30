use std::fmt::Display;
use std::ops::{Range, RangeInclusive};

use super::{
    SoleItemExpectedError, covers_range, covers_range_inclusive, overlaps, overlaps_inclusive,
    to_fs_range, to_fs_range_inclusive,
};

/// Range core extensions from ActiveSupport.
pub trait RangeExt<T> {
    /// Return `true` if `self` and `other` overlap.
    fn overlaps(&self, other: &Self) -> bool
    where
        T: PartialOrd;

    /// Alias of `overlaps`, matching `Range#overlap?`.
    fn overlap(&self, other: &Self) -> bool
    where
        T: PartialOrd,
    {
        self.overlaps(other)
    }

    /// Return `true` if `self` fully covers `other`.
    fn covers_range(&self, other: &Self) -> bool
    where
        T: PartialOrd;

    /// Format range using named format (e.g. `"db"`).
    fn to_fs(&self, format: &str) -> String
    where
        T: Display;

    /// Return the sole item in this range if it yields exactly one element.
    fn sole_item(&self) -> Result<T, SoleItemExpectedError>
    where
        Self: Clone + Iterator<Item = T>;
}

impl<T> RangeExt<T> for Range<T> {
    fn overlaps(&self, other: &Self) -> bool
    where
        T: PartialOrd,
    {
        overlaps(self, other)
    }

    fn covers_range(&self, other: &Self) -> bool
    where
        T: PartialOrd,
    {
        covers_range(self, other)
    }

    fn to_fs(&self, format: &str) -> String
    where
        T: Display,
    {
        to_fs_range(self, format)
    }

    fn sole_item(&self) -> Result<T, SoleItemExpectedError>
    where
        Self: Clone + Iterator<Item = T>,
    {
        let mut iter = self.clone();
        match iter.next() {
            None => Err(SoleItemExpectedError("no item found".to_string())),
            Some(first) => {
                if iter.next().is_some() {
                    Err(SoleItemExpectedError("multiple items found".to_string()))
                } else {
                    Ok(first)
                }
            }
        }
    }
}

impl<T> RangeExt<T> for RangeInclusive<T> {
    fn overlaps(&self, other: &Self) -> bool
    where
        T: PartialOrd,
    {
        overlaps_inclusive(self, other)
    }

    fn covers_range(&self, other: &Self) -> bool
    where
        T: PartialOrd,
    {
        covers_range_inclusive(self, other)
    }

    fn to_fs(&self, format: &str) -> String
    where
        T: Display,
    {
        to_fs_range_inclusive(self, format)
    }

    fn sole_item(&self) -> Result<T, SoleItemExpectedError>
    where
        Self: Clone + Iterator<Item = T>,
    {
        let mut iter = self.clone();
        match iter.next() {
            None => Err(SoleItemExpectedError("no item found".to_string())),
            Some(first) => {
                if iter.next().is_some() {
                    Err(SoleItemExpectedError("multiple items found".to_string()))
                } else {
                    Ok(first)
                }
            }
        }
    }
}
