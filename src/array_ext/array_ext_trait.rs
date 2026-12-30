use crate::array_ext::{
    compact_blank, fifth, forty_two, fourth, from, in_groups, in_groups_of, including, inquiry,
    many, second, second_to_last, sole, split, third, third_to_last, to, to_sentence, without,
};
use crate::array_inquirer::ArrayInquirer;
use crate::blank::Blank;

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
    /// Second-to-last element.
    fn second_to_last(&self) -> Option<&T>;
    /// Third-to-last element.
    fn third_to_last(&self) -> Option<&T>;
    /// Slice from an index.
    fn from(&self, index: isize) -> &[T];
    /// Slice up to an index.
    fn to(&self, index: isize) -> &[T];
    /// True if more than one element.
    fn many(&self) -> bool;
    /// The sole element if exactly one.
    fn sole(&self) -> Option<&T>;
    /// Return a new `Vec` including `values`.
    fn including(&self, values: &[T]) -> Vec<T>
    where
        T: Clone;
    /// Elements excluding given values.
    fn without(&self, values: &[T]) -> Vec<T>
    where
        T: PartialEq + Clone;
    /// Alias of `without`, matching `Array#excluding`.
    fn excluding(&self, values: &[T]) -> Vec<T>
    where
        T: PartialEq + Clone,
    {
        self.without(values)
    }
    /// Wrap in an `ArrayInquirer`.
    fn inquiry(&self) -> ArrayInquirer<T>
    where
        T: Clone;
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
        second(self)
    }
    fn third(&self) -> Option<&T> {
        third(self)
    }
    fn fourth(&self) -> Option<&T> {
        fourth(self)
    }
    fn fifth(&self) -> Option<&T> {
        fifth(self)
    }
    fn forty_two(&self) -> Option<&T> {
        forty_two(self)
    }
    fn second_to_last(&self) -> Option<&T> {
        second_to_last(self)
    }
    fn third_to_last(&self) -> Option<&T> {
        third_to_last(self)
    }
    fn from(&self, index: isize) -> &[T] {
        from(self, index)
    }
    fn to(&self, index: isize) -> &[T] {
        to(self, index)
    }
    fn many(&self) -> bool {
        many(self)
    }
    fn sole(&self) -> Option<&T> {
        sole(self)
    }
    fn including(&self, values: &[T]) -> Vec<T>
    where
        T: Clone,
    {
        including(self, values)
    }
    fn without(&self, values: &[T]) -> Vec<T>
    where
        T: PartialEq + Clone,
    {
        without(self, values)
    }
    fn inquiry(&self) -> ArrayInquirer<T>
    where
        T: Clone,
    {
        inquiry(self)
    }
    fn compact_blank(&self) -> Vec<T>
    where
        T: Blank + Clone,
    {
        compact_blank(self)
    }
    fn split(&self, value: &T) -> Vec<Vec<T>>
    where
        T: PartialEq + Clone,
    {
        split(self, value)
    }
    fn in_groups(&self, number: usize) -> Vec<Vec<T>>
    where
        T: Clone,
    {
        in_groups(self, number)
    }
    fn in_groups_of(&self, size: usize) -> Vec<Vec<Option<T>>>
    where
        T: Clone,
    {
        in_groups_of(self, size)
    }
    fn to_sentence(&self) -> String
    where
        T: ToString,
    {
        to_sentence(self)
    }
}
