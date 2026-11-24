//! The `open-architect` executable. See the `oa_cli` library for details.

use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    let cli = oa_cli::Cli::parse();
    match oa_cli::run(&cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
