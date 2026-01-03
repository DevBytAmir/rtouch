//! # rtouch
//!
//! A Rust library and command-line utility for creating files
//! and updating their access and modification timestamps.

pub mod args;
pub mod error;
pub mod time;
pub mod touch;

pub use error::{Result, TouchError};
