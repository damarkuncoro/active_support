//! Object-level helpers from ActiveSupport (`blank?`/`present?` live in `blank`).

mod is_in;
mod object_ext_trait;
mod presence_cloned;
mod presence_in;
mod to_query;

pub use is_in::is_in;
pub use object_ext_trait::ObjectExt;
pub use presence_cloned::presence_cloned;
pub use presence_in::presence_in;
pub use to_query::{to_query, to_query_with_namespace};
