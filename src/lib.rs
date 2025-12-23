//! A library and command-line tool that creates files and updates their access and
//! modification timestamps, like the Unix `touch` command.

pub mod args;
pub mod error;
pub mod time;
pub mod touch;

pub use error::{Result, TouchError};
