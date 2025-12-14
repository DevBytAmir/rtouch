//! Binary entry point for rtouch command-line tool.

use clap::Parser;
use rtouch::{args::Args, touch::touch_file};

fn main() {
    let args = Args::parse();
    let mut exit_code = 0;

    for file in &args.files {
        if let Err(e) = touch_file(file, &args) {
            eprintln!("rtouch: {e}");
            exit_code = 1;
        }
    }

    if exit_code != 0 {
        std::process::exit(exit_code);
    }
}
