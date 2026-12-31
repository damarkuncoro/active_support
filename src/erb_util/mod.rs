//! HTML and JSON escaping utilities from `core_ext/erb/util.rb`.

mod h;
mod html_escape;
mod html_escape_once;
mod is_html_entity;
mod j;
mod json_escape;

pub use h::h;
pub use html_escape::html_escape;
pub use html_escape_once::html_escape_once;
pub use j::j;
pub use json_escape::json_escape;
