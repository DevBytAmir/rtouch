//! End-to-end tests that run the `rtouch` binary.

use std::fs;
use std::process::{Command, Output};
use tempfile::tempdir;

fn rtouch(dir: &std::path::Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rtouch"))
        .current_dir(dir)
        .args(args)
        .output()
        .expect("rtouch should run")
}

#[test]
fn creates_every_file_given() {
    let dir = tempdir().unwrap();
    let out = rtouch(dir.path(), &["a.txt", "b.txt", "c.txt"]);

    assert!(out.status.success());
    for name in ["a.txt", "b.txt", "c.txt"] {
        assert!(dir.path().join(name).exists(), "{name} should exist");
    }
}

#[test]
fn keeps_going_after_a_failing_file_and_exits_with_1() {
    let dir = tempdir().unwrap();
    let out = rtouch(dir.path(), &["a.txt", "missing-dir/x.txt", "b.txt"]);

    assert_eq!(out.status.code(), Some(1));
    assert!(dir.path().join("a.txt").exists());
    assert!(dir.path().join("b.txt").exists());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.starts_with("rtouch: "), "stderr was: {stderr}");
    assert!(stderr.contains("x.txt"), "stderr was: {stderr}");
}

#[test]
fn no_create_skips_missing_files_without_an_error() {
    let dir = tempdir().unwrap();
    let out = rtouch(dir.path(), &["-c", "ghost.txt"]);

    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stderr), "");
    assert!(!dir.path().join("ghost.txt").exists());
}

#[test]
fn rejects_a_and_m_together() {
    let dir = tempdir().unwrap();
    let out = rtouch(dir.path(), &["-a", "-m", "f.txt"]);

    assert_eq!(out.status.code(), Some(2));
    assert!(!dir.path().join("f.txt").exists());
}

#[test]
fn rejects_reference_and_date_together() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("ref.txt"), "").unwrap();
    let out = rtouch(
        dir.path(),
        &["-r", "ref.txt", "-d", "2024-12-25 12:00:00", "f.txt"],
    );

    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn reports_an_invalid_date() {
    let dir = tempdir().unwrap();
    let out = rtouch(dir.path(), &["-d", "next tuesday", "f.txt"]);

    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("invalid date format 'next tuesday'"),
        "stderr was: {stderr}"
    );
    assert!(!dir.path().join("f.txt").exists());
}

#[test]
fn reports_a_bad_date_once_for_many_files() {
    let dir = tempdir().unwrap();
    let out = rtouch(
        dir.path(),
        &["-d", "next tuesday", "a.txt", "b.txt", "c.txt"],
    );

    assert_eq!(out.status.code(), Some(1));
    assert_eq!(String::from_utf8_lossy(&out.stderr).lines().count(), 1);
}

#[test]
fn gives_every_file_the_same_time() {
    let dir = tempdir().unwrap();
    let out = rtouch(dir.path(), &["a.txt", "b.txt", "c.txt"]);
    assert!(out.status.success());

    let mtime = |name: &str| {
        fs::metadata(dir.path().join(name))
            .unwrap()
            .modified()
            .unwrap()
    };
    assert_eq!(mtime("a.txt"), mtime("b.txt"));
    assert_eq!(mtime("b.txt"), mtime("c.txt"));
}

#[test]
fn needs_at_least_one_file() {
    let dir = tempdir().unwrap();
    let out = rtouch(dir.path(), &[]);

    assert_eq!(out.status.code(), Some(2));
}
