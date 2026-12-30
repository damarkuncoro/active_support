//! Array core extensions from ActiveSupport.

use crate::blank::Blank;

mod positional;
mod slice;
mod sole;
mod without;
mod compact_blank;
mod split;
mod in_groups;
mod to_sentence;

pub use positional::{fifth, forty_two, fourth, second, third};
pub use slice::{from, to};
pub use sole::{many, sole};
pub use without::without;
pub use compact_blank::compact_blank;
pub use split::split;
pub use in_groups::{in_groups, in_groups_of};
pub use to_sentence::to_sentence;

/// Array core extensions from ActiveSupport.
pub trait ArrayExt<T> {
    /// Second element.
    fn second(&self) -> Option<&T>;
    /// Third element.
    fn third(&self) -> Option<&T>;
    /// Fourth element.
    fn fourth(&self) -> Option<&T>;
    /// Fifth element.
    fn fifth(&self) -> Option<&T>;
    /// Element at index 41.
    fn forty_two(&self) -> Option<&T>;
    /// Slice from an index.
    fn from(&self, index: isize) -> &[T];
    /// Slice up to an index.
    fn to(&self, index: isize) -> &[T];
    /// True if more than one element.
    fn many(&self) -> bool;
    /// The sole element if exactly one.
    fn sole(&self) -> Option<&T>;
    /// Elements excluding given values.
    fn without(&self, values: &[T]) -> Vec<T>
    where
        T: PartialEq + Clone;
    /// Remove blank elements.
    fn compact_blank(&self) -> Vec<T>
    where
        T: Blank + Clone;
    /// Split into groups by a value.
    fn split(&self, value: &T) -> Vec<Vec<T>>
    where
        T: PartialEq + Clone;
    /// Split into n groups.
    fn in_groups(&self, number: usize) -> Vec<Vec<T>>
    where
        T: Clone;
    /// Split into groups of size.
    fn in_groups_of(&self, size: usize) -> Vec<Vec<Option<T>>>
    where
        T: Clone;
    /// Join elements into a sentence.
    fn to_sentence(&self) -> String
    where
        T: ToString;
}

impl<T> ArrayExt<T> for [T] {
    fn second(&self) -> Option<&T> {
        positional::second(self)
    }
    fn third(&self) -> Option<&T> {
        positional::third(self)
    }
    fn fourth(&self) -> Option<&T> {
        positional::fourth(self)
    }
    fn fifth(&self) -> Option<&T> {
        positional::fifth(self)
    }
    fn forty_two(&self) -> Option<&T> {
        positional::forty_two(self)
    }
    fn from(&self, index: isize) -> &[T] {
        slice::from(self, index)
    }
    fn to(&self, index: isize) -> &[T] {
        slice::to(self, index)
    }
    fn many(&self) -> bool {
        sole::many(self)
    }
    fn sole(&self) -> Option<&T> {
        sole::sole(self)
    }
    fn without(&self, values: &[T]) -> Vec<T>
    where
        T: PartialEq + Clone,
    {
        without::without(self, values)
    }
    fn compact_blank(&self) -> Vec<T>
    where
        T: Blank + Clone,
    {
        compact_blank::compact_blank(self)
    }
    fn split(&self, value: &T) -> Vec<Vec<T>>
    where
        T: PartialEq + Clone,
    {
        split::split(self, value)
    }
    fn in_groups(&self, number: usize) -> Vec<Vec<T>>
    where
        T: Clone,
    {
        in_groups::in_groups(self, number)
    }
    fn in_groups_of(&self, size: usize) -> Vec<Vec<Option<T>>>
    where
        T: Clone,
    {
        in_groups::in_groups_of(self, size)
    }
    fn to_sentence(&self) -> String
    where
        T: ToString,
    {
        to_sentence::to_sentence(self)
    }
}
