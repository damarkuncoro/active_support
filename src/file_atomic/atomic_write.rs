use super::unique_temp_path::unique_temp_path;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

/// Atomically write `contents` to `path` by writing to a sibling temporary file,
/// syncing it, and renaming it into place.
///
/// Mirrors `File.atomic_write` from ActiveSupport.
pub fn atomic_write(path: impl AsRef<Path>, contents: &[u8]) -> io::Result<()> {
    let target = path.as_ref();
    let parent = target
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    let temp_path = unique_temp_path(parent);

    let write_res = (|| -> io::Result<()> {
        let mut file = File::create(&temp_path)?;
        file.write_all(contents)?;
        file.sync_all()?;
        Ok(())
    })();

    if let Err(err) = write_res {
        let _ = fs::remove_file(&temp_path);
        return Err(err);
    }

    if let Err(err) = fs::rename(&temp_path, target) {
        let _ = fs::remove_file(&temp_path);
        return Err(err);
    }

    Ok(())
}
