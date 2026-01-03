//! Error types used by rtouch.

use std::path::PathBuf;
use thiserror::Error;

/// Result type for rtouch operations.
///
/// This is a convenience alias for results that return a [`TouchError`].
pub type Result<T> = std::result::Result<T, TouchError>;

/// Errors that can occur while creating files or updating file timestamps.
#[derive(Error, Debug)]
pub enum TouchError {
    /// An I/O error occurred while accessing a file.
    #[error("{path}: {source}")]
    Io {
        /// Path associated with the error.
        path: PathBuf,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },

    /// An invalid date string was provided.
    #[error("invalid date format '{input}': expected 'YYYY-MM-DD HH:MM:SS' or RFC 3339")]
    InvalidDate {
        /// The invalid date string.
        input: String,
    },

    /// The specified date is before the Unix epoch.
    #[error("date is before Unix epoch (1970-01-01)")]
    DateBeforeEpoch,

    /// Failed to access the reference file.
    #[error("cannot stat reference file '{path}': {source}")]
    ReferenceFile {
        /// Path to the reference file.
        path: PathBuf,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },
}

impl TouchError {
    /// Create an I/O error associated with a specific path.
    pub fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }

    /// Create an error for a failed reference file lookup.
    pub fn reference(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::ReferenceFile {
            path: path.into(),
            source,
        }
    }

    /// Create an error for an invalid date string.
    pub fn invalid_date(input: impl Into<String>) -> Self {
        Self::InvalidDate {
            input: input.into(),
        }
    }
}
