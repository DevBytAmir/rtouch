//! Command-line argument parsing for rtouch.

use clap::Parser;
use std::path::PathBuf;

/// Command-line interface for the rtouch utility.
///
/// Creates files and updates their access and modification timestamps
/// according to the provided options.
#[derive(Parser, Debug, Clone)]
#[command(name = "rtouch")]
#[command(author, version, about)]
#[command(after_help = "For more information, visit: https://github.com/DevBytAmir/rtouch")]
pub struct Args {
    /// Files to create or update.
    ///
    /// Each file is created if it does not exist (unless `-c` is specified),
    /// and its timestamps are updated according to the provided options.
    #[arg(required = true, value_name = "FILE")]
    pub files: Vec<PathBuf>,

    /// Do not create files.
    ///
    /// When set, `rtouch` updates timestamps only for existing files.
    /// Non-existent files are silently skipped.
    #[arg(short = 'c', long = "no-create")]
    pub no_create: bool,

    /// Update only the access time.
    ///
    /// Preserves the modification time. Cannot be used together with `-m`.
    #[arg(short = 'a', conflicts_with = "modify_only")]
    pub access_only: bool,

    /// Update only the modification time.
    ///
    /// Preserves the access time. Cannot be used together with `-a`.
    #[arg(short = 'm', conflicts_with = "access_only")]
    pub modify_only: bool,

    /// Use timestamps from a reference file.
    ///
    /// Copies both access and modification times from the specified file.
    /// The reference file must exist and be readable.
    #[arg(
        short = 'r',
        long = "reference",
        value_name = "FILE",
        conflicts_with = "date"
    )]
    pub reference: Option<PathBuf>,

    /// Use the specified time instead of the current time
    ///
    /// Set the timestamps to a specific date and time.
    ///
    /// Accepted formats:
    /// - `YYYY-MM-DD HH:MM:SS` (e.g., "2024-12-25 12:00:00"), in local time
    /// - ISO 8601 / RFC 3339 (e.g., "2024-12-25T12:00:00Z"), with its own offset
    ///
    /// Dates before the Unix epoch (1970-01-01) are not supported.
    #[arg(
        short = 'd',
        long = "date",
        value_name = "STRING",
        conflicts_with = "reference"
    )]
    pub date: Option<String>,
}
