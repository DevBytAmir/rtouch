//! Core timestamp manipulation functionality.

use crate::args::Args;
use crate::error::{Result, TouchError};
use std::fs::OpenOptions;
use std::path::Path;
use std::time::SystemTime;

/// Creates the file if needed and updates its timestamps as `args` asks.
/// # Errors
/// Fails if the file cannot be created or updated.
pub fn touch_file(path: &Path, args: &Args) -> Result<()> {
    let now = SystemTime::now();
    let (new_access_time, new_modify_time) = (now, now);

    if !path.exists() {
        if args.no_create {
            return Ok(());
        }
        create_file(path)?;
    }

    set_file_times(path, new_access_time, new_modify_time)?;

    Ok(())
}

/// Create an empty file.
fn create_file(path: &Path) -> Result<()> {
    OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(path)
        .map_err(|e| TouchError::io(path, e))?;
    Ok(())
}

/// Update file timestamps.
fn set_file_times(path: &Path, atime: SystemTime, mtime: SystemTime) -> Result<()> {
    filetime::set_file_times(
        path,
        filetime::FileTime::from_system_time(atime),
        filetime::FileTime::from_system_time(mtime),
    )
    .map_err(|e| TouchError::io(path, e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::thread;
    use std::time::Duration;
    use tempfile::tempdir;

    fn default_args() -> Args {
        Args {
            files: vec![],
            no_create: false,
        }
    }

    #[test]
    fn creates_new_file() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("new.txt");

        assert!(!file.exists());
        touch_file(&file, &default_args()).unwrap();
        assert!(file.exists());
    }

    #[test]
    fn respects_no_create_flag() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("missing.txt");
        let mut args = default_args();
        args.no_create = true;

        touch_file(&file, &args).unwrap();
        assert!(!file.exists());
    }

    #[test]
    fn updates_existing_file_mtime() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("existing.txt");
        fs::write(&file, "test").unwrap();

        let old_mtime = fs::metadata(&file).unwrap().modified().unwrap();
        thread::sleep(Duration::from_millis(10));

        touch_file(&file, &default_args()).unwrap();

        let new_mtime = fs::metadata(&file).unwrap().modified().unwrap();
        assert!(new_mtime > old_mtime);
    }
}
