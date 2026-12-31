use super::json_escape::json_escape;

/// Alias of `json_escape`, mirroring `ERB::Util.j`.
pub fn j(s: &str) -> String {
    json_escape(s)
}
