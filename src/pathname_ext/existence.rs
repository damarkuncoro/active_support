use std::path::Path;

/// Return `Some(path)` if the path exists on disk, otherwise `None`.
///
/// Mirrors `Pathname#existence` from ActiveSupport.
pub fn existence(path: &Path) -> Option<&Path> {
    if path.exists() {
        Some(path)
    } else {
        None
    }
}
