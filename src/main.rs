mod features;
mod shared;

use std::process::ExitCode;

fn main() -> ExitCode {
    features::cli::run()
}
