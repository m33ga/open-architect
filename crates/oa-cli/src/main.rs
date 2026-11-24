//! The `open-architect` executable. See the `oa_cli` library for details.

use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    let cli = oa_cli::Cli::parse();
    let stdout = std::io::stdout();
    match oa_cli::run(&cli, &mut stdout.lock()) {
        Ok(oa_cli::Status::Success) => ExitCode::SUCCESS,
        Ok(oa_cli::Status::Findings) => ExitCode::from(2),
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
