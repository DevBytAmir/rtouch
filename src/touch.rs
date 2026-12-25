//! Core timestamp manipulation functionality.

use crate::args::Args;
use crate::error::{Result, TouchError};
use crate::time::parse_date;
use std::fs::{self, OpenOptions};
use std::path::Path;
use std::time::SystemTime;

/// Creates the file if needed and updates its timestamps as `args` asks.
/// # Errors
/// Fails if the file cannot be created, read or updated, or the date or reference is invalid.
pub fn touch_file(path: &Path, args: &Args) -> Result<()> {
    touch_file_at(path, args, resolve_times(args)?)
}

/// Like [`touch_file`], with the new times already picked by [`resolve_times`].
/// # Errors
/// Fails if the file cannot be created, read or updated.
pub fn touch_file_at(path: &Path, args: &Args, new_times: (SystemTime, SystemTime)) -> Result<()> {
    let (new_access_time, new_modify_time) = new_times;

    if !path.exists() {
        if args.no_create {
            return Ok(());
        }
        create_file(path)?;
    }

    let metadata = fs::metadata(path).map_err(|e| TouchError::io(path, e))?;

    let old_access_time = metadata.accessed().unwrap_or(new_access_time);
    let old_modify_time = metadata.modified().unwrap_or(new_modify_time);

    let access_time = if should_update_atime(args) {
        new_access_time
    } else {
        old_access_time
    };

    let modify_time = if should_update_mtime(args) {
        new_modify_time
    } else {
        old_modify_time
    };

    set_file_times(path, access_time, modify_time)?;

    Ok(())
}

/// Picks the new times once for every file: the reference file's, else the date, else now.
/// # Errors
/// Fails if the date is invalid or the reference file cannot be read.
pub fn resolve_times(args: &Args) -> Result<(SystemTime, SystemTime)> {
    if let Some(ref_file) = &args.reference {
        get_reference_times(ref_file)
    } else if let Some(date_str) = &args.date {
        let time = parse_date(date_str)?;
        Ok((time, time))
    } else {
        let now = SystemTime::now();
        Ok((now, now))
    }
}

/// Get timestamps from a reference file.
fn get_reference_times(path: &Path) -> Result<(SystemTime, SystemTime)> {
    let metadata = fs::metadata(path).map_err(|e| TouchError::reference(path, e))?;

    let atime = metadata
        .accessed()
        .map_err(|e| TouchError::reference(path, e))?;

    let mtime = metadata
        .modified()
        .map_err(|e| TouchError::reference(path, e))?;

    Ok((atime, mtime))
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

/// Check if access time should be updated.
const fn should_update_atime(args: &Args) -> bool {
    !args.modify_only || args.access_only
}

/// Check if modification time should be updated.
const fn should_update_mtime(args: &Args) -> bool {
    !args.access_only || args.modify_only
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Duration;
    use tempfile::tempdir;

    fn default_args() -> Args {
        Args {
            files: vec![],
            no_create: false,
            access_only: false,
            modify_only: false,
            reference: None,
            date: None,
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

    #[test]
    fn access_only_preserves_mtime() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("file.txt");
        fs::write(&file, "test").unwrap();

        let old_mtime = fs::metadata(&file).unwrap().modified().unwrap();
        thread::sleep(Duration::from_millis(10));

        let mut args = default_args();
        args.access_only = true;
        touch_file(&file, &args).unwrap();

        let new_mtime = fs::metadata(&file).unwrap().modified().unwrap();
        assert_eq!(old_mtime, new_mtime);
    }

    #[test]
    fn modify_only_preserves_atime() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("file.txt");
        fs::write(&file, "test").unwrap();

        let old_atime = fs::metadata(&file).unwrap().accessed().unwrap();
        thread::sleep(Duration::from_millis(10));

        let mut args = default_args();
        args.modify_only = true;
        touch_file(&file, &args).unwrap();

        let new_atime = fs::metadata(&file).unwrap().accessed().unwrap();
        assert_eq!(old_atime, new_atime);
    }

    #[test]
    fn copies_timestamp_from_reference() {
        let dir = tempdir().unwrap();
        let ref_file = dir.path().join("reference.txt");
        let target = dir.path().join("target.txt");

        fs::write(&ref_file, "ref").unwrap();
        thread::sleep(Duration::from_millis(10));
        fs::write(&target, "target").unwrap();

        let reference = fs::metadata(&ref_file).unwrap();

        let mut args = default_args();
        args.reference = Some(ref_file);
        touch_file(&target, &args).unwrap();

        let copied = fs::metadata(&target).unwrap();
        assert_eq!(copied.modified().unwrap(), reference.modified().unwrap());
        assert_eq!(copied.accessed().unwrap(), reference.accessed().unwrap());
    }

    #[test]
    fn sets_specific_date() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("dated.txt");
        fs::write(&file, "test").unwrap();

        let mut args = default_args();
        args.date = Some("2024-01-01 12:00:00".to_string());

        touch_file(&file, &args).unwrap();

        let expected = parse_date("2024-01-01 12:00:00").unwrap();
        let metadata = fs::metadata(&file).unwrap();
        assert_eq!(metadata.modified().unwrap(), expected);
        assert_eq!(metadata.accessed().unwrap(), expected);
    }

    #[test]
    fn handles_nonexistent_reference() {
        let dir = tempdir().unwrap();
        let target = dir.path().join("target.txt");
        fs::write(&target, "test").unwrap();

        let mut args = default_args();
        args.reference = Some(dir.path().join("missing.txt"));

        let result = touch_file(&target, &args);
        assert!(result.is_err());
    }

    #[test]
    fn handles_invalid_date() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("file.txt");
        fs::write(&file, "test").unwrap();

        let mut args = default_args();
        args.date = Some("invalid date".to_string());

        let result = touch_file(&file, &args);
        assert!(result.is_err());
    }
}
