//! Command-line argument parsing for rtouch.

use clap::Parser;
use std::path::PathBuf;

/// Creates files and updates their access and modification timestamps.
#[derive(Parser, Debug, Clone)]
#[command(name = "rtouch")]
#[command(author, version, about)]
#[command(after_help = "For more information, visit: https://github.com/DevBytAmir/rtouch")]
pub struct Args {
    /// Files to create or update. Each missing file is created, unless `-c` is given.
    #[arg(required = true, value_name = "FILE")]
    pub files: Vec<PathBuf>,

    /// Do not create files. Missing files are skipped without an error.
    #[arg(short = 'c', long = "no-create")]
    pub no_create: bool,

    /// Update only the access time. Cannot be used together with `-m`.
    #[arg(short = 'a', conflicts_with = "modify_only")]
    pub access_only: bool,

    /// Update only the modification time. Cannot be used together with `-a`.
    #[arg(short = 'm', conflicts_with = "access_only")]
    pub modify_only: bool,

    /// Copy both times from FILE, which must exist and be readable.
    #[arg(
        short = 'r',
        long = "reference",
        value_name = "FILE",
        conflicts_with = "date"
    )]
    pub reference: Option<PathBuf>,

    /// Use this date instead of the current time. Dates before 1970 are not supported.
    /// Formats: `YYYY-MM-DD HH:MM:SS` in local time, or RFC 3339 with its own offset.
    #[arg(
        short = 'd',
        long = "date",
        value_name = "STRING",
        conflicts_with = "reference"
    )]
    pub date: Option<String>,
}
