//! Binary entry point for rtouch command-line tool.

use clap::Parser;
use rtouch::{
    args::Args,
    touch::{resolve_times, touch_file_at},
};

fn main() {
    let args = Args::parse();

    // Picked once, so a bad date is reported once and every file gets the same time.
    let times = match resolve_times(&args) {
        Ok(times) => times,
        Err(e) => {
            eprintln!("rtouch: {e}");
            std::process::exit(1);
        }
    };

    let mut exit_code = 0;
    for file in &args.files {
        if let Err(e) = touch_file_at(file, &args, times) {
            eprintln!("rtouch: {e}");
            exit_code = 1;
        }
    }

    if exit_code != 0 {
        std::process::exit(exit_code);
    }
}
