use super::html_escape::html_escape;

/// Alias of `html_escape`, mirroring `ERB::Util.h`.
pub fn h(s: &str) -> String {
    html_escape(s)
}
