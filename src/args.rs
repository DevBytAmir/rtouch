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
}
