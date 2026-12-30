//! Object-level helpers from ActiveSupport (`blank?`/`present?` live in `blank`).

mod is_in;
mod object_ext_trait;
mod presence_cloned;
mod to_query;

pub use is_in::is_in;
pub use object_ext_trait::ObjectExt;
pub use presence_cloned::presence_cloned;
pub use to_query::{to_query, to_query_with_namespace};
