use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Tracks modification timestamps and file existence for a list of paths,
/// mirroring `ActiveSupport::FileUpdateChecker`.
pub struct FileUpdateChecker {
    files: Vec<PathBuf>,
    last_count: usize,
    last_updated_at: SystemTime,
}

impl FileUpdateChecker {
    /// Create a new checker initialized with the current state of `files`.
    pub fn new(files: impl IntoIterator<Item = PathBuf>) -> Self {
        let files: Vec<PathBuf> = files.into_iter().collect();
        let (last_count, last_updated_at) = snapshot(&files);
        Self {
            files,
            last_count,
            last_updated_at,
        }
    }

    /// Return `true` if any watched file was added, removed, or modified since
    /// the last snapshot.
    pub fn is_updated(&self) -> bool {
        let (count, updated_at) = snapshot(&self.files);
        count != self.last_count || updated_at > self.last_updated_at
    }

    /// Refresh the stored snapshot and run `action`.
    pub fn execute<R, F>(&mut self, action: F) -> R
    where
        F: FnOnce() -> R,
    {
        let (count, updated_at) = snapshot(&self.files);
        self.last_count = count;
        self.last_updated_at = updated_at;
        action()
    }

    /// Run `action` and refresh the snapshot only if a change was detected.
    ///
    /// Returns `Some(result)` if executed, or `None` if nothing changed.
    pub fn execute_if_updated<R, F>(&mut self, action: F) -> Option<R>
    where
        F: FnOnce() -> R,
    {
        if self.is_updated() {
            Some(self.execute(action))
        } else {
            None
        }
    }
}

fn snapshot(files: &[PathBuf]) -> (usize, SystemTime) {
    let mut count = 0usize;
    let mut max_mtime = UNIX_EPOCH;
    for path in files {
        if let Ok(meta) = fs::metadata(path) {
            count += 1;
            if let Ok(mtime) = meta.modified() {
                if mtime > max_mtime {
                    max_mtime = mtime;
                }
            }
        }
    }
    (count, max_mtime)
}
