use std::collections::HashMap;
use crate::enumerable_ext::{exclude, group_by, index_by, maximum, minimum, pluck, sum, tally};

/// Enumerable core extensions from ActiveSupport.
pub trait EnumerableExt<T> {
    /// Sum elements in slice.
    fn sum(&self) -> T
    where
        T: Clone + std::iter::Sum<T>;

    /// Index slice elements by a key generator function.
    fn index_by<K, F>(&self, f: F) -> HashMap<K, T>
    where
        K: Eq + std::hash::Hash,
        T: Clone,
        F: Fn(&T) -> K;

    /// Group slice elements by a key generator function.
    fn group_by<K, F>(&self, f: F) -> HashMap<K, Vec<T>>
    where
        K: Eq + std::hash::Hash,
        T: Clone,
        F: Fn(&T) -> K;

    /// Extract a field value from each element.
    fn pluck<U, F>(&self, f: F) -> Vec<U>
    where
        F: Fn(&T) -> U;

    /// Return true if slice does not contain `item`.
    fn exclude(&self, item: &T) -> bool
    where
        T: PartialEq;

    /// Count occurrences of each element in slice.
    fn tally(&self) -> HashMap<T, usize>
    where
        T: Eq + std::hash::Hash + Clone;

    /// Minimum element.
    fn minimum(&self) -> Option<&T>
    where
        T: Ord;

    /// Maximum element.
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
