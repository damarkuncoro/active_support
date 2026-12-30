//! `blank?`, `present?` and `presence` from ActiveSupport.

mod blank_trait;
mod impl_bool;
mod impl_primitives;
mod impl_str;
mod impl_option;
mod impl_collections;

pub use blank_trait::{Blank, Present};
