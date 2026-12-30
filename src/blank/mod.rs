//! `blank?`, `present?` and `presence` from ActiveSupport.

mod blank_trait;
mod impl_bool;
mod impl_hash_map;
mod impl_hash_set;
mod impl_option;
mod impl_path;
mod impl_primitives;
mod impl_slice;
mod impl_str;
mod impl_string;
mod impl_unit;
mod impl_vec;

pub use blank_trait::{Blank, Present};
