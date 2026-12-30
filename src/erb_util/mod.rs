//! HTML and JSON escaping utilities from `core_ext/erb/util.rb`.

mod html_escape;
mod json_escape;

pub use html_escape::{h, html_escape, html_escape_once};
pub use json_escape::{j, json_escape};
