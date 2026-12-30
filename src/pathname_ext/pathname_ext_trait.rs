use std::path::{Path, PathBuf};

use super::existence;

/// Pathname core extensions from ActiveSupport.
pub trait PathnameExt {
    /// Return `Some(path)` if the path exists, otherwise `None`.
    fn existence(&self) -> Option<&Path>;
}

impl PathnameExt for Path {
    fn existence(&self) -> Option<&Path> {
        existence(self)
    }
}

impl PathnameExt for PathBuf {
    fn existence(&self) -> Option<&Path> {
        existence(self.as_path())
    }
}
