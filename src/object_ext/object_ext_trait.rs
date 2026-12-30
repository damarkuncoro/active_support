use crate::blank::Blank;
use crate::object_ext::{is_in, presence_cloned};

/// Object-level helpers from ActiveSupport.
pub trait ObjectExt: Blank {
    /// ActiveSupport's `in?`: returns true if self is contained in `collection`.
    fn is_in<T>(&self, collection: &[T]) -> bool
    where
        Self: PartialEq<T> + Sized,
    {
        is_in(self, collection)
    }

    /// ActiveSupport's `presence`: returns a clone if present.
    fn presence_cloned(&self) -> Option<Self>
    where
        Self: Clone,
    {
        presence_cloned(self)
    }
}

impl<T: Blank> ObjectExt for T {}
