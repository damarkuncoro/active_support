//! Enumerable core extensions from ActiveSupport.

use std::collections::HashMap;

mod sum;
mod index_by;
mod group_by;
mod pluck;
mod exclude;
mod tally;
mod min_max;

pub use sum::sum;
pub use index_by::index_by;
pub use group_by::group_by;
pub use pluck::pluck;
pub use exclude::exclude;
pub use tally::tally;
pub use min_max::{maximum, minimum};

/// Enumerable core extensions from ActiveSupport.
pub trait EnumerableExt<T> {
    /// Sum.
    fn sum(&self) -> T
    where
        T: Clone + std::iter::Sum<T>;

    /// Index_by.
    fn index_by<K, F>(&self, f: F) -> HashMap<K, T>
    where
        K: Eq + std::hash::Hash,
        T: Clone,
        F: Fn(&T) -> K;

    /// Group_by.
    fn group_by<K, F>(&self, f: F) -> HashMap<K, Vec<T>>
    where
        K: Eq + std::hash::Hash,
        T: Clone,
        F: Fn(&T) -> K;

    /// Pluck.
    fn pluck<U, F>(&self, f: F) -> Vec<U>
    where
        F: Fn(&T) -> U;

    /// Exclude.
    fn exclude(&self, item: &T) -> bool
    where
        T: PartialEq;

    /// Tally.
    fn tally(&self) -> HashMap<T, usize>
    where
        T: Eq + std::hash::Hash + Clone;

    /// Minimum.
    fn minimum(&self) -> Option<&T>
    where
        T: Ord;

    /// Maximum.
    fn maximum(&self) -> Option<&T>
    where
        T: Ord;
}

impl<T> EnumerableExt<T> for [T] {
    fn sum(&self) -> T
    where
        T: Clone + std::iter::Sum<T>,
    {
        sum(self)
    }

    fn index_by<K, F>(&self, f: F) -> HashMap<K, T>
    where
        K: Eq + std::hash::Hash,
        T: Clone,
        F: Fn(&T) -> K,
    {
        index_by(self, f)
    }

    fn group_by<K, F>(&self, f: F) -> HashMap<K, Vec<T>>
    where
        K: Eq + std::hash::Hash,
        T: Clone,
        F: Fn(&T) -> K,
    {
        group_by(self, f)
    }

    fn pluck<U, F>(&self, f: F) -> Vec<U>
    where
        F: Fn(&T) -> U,
    {
        pluck(self, f)
    }

    fn exclude(&self, item: &T) -> bool
    where
        T: PartialEq,
    {
        exclude(self, item)
    }

    fn tally(&self) -> HashMap<T, usize>
    where
        T: Eq + std::hash::Hash + Clone,
    {
        tally(self)
    }

    fn minimum(&self) -> Option<&T>
    where
        T: Ord,
    {
        minimum(self)
    }

    fn maximum(&self) -> Option<&T>
    where
        T: Ord,
    {
        maximum(self)
    }
}
