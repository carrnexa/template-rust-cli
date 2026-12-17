//! The bundled example command.

use app_name_core::example::run_example;
use clap::Args;

use crate::exit_code::ExitCode;

/// Arguments for the example command.
#[derive(Debug, Args)]
pub(crate) struct ExampleArgs {
    /// Force the example command to fail.
    #[arg(short, long)]
    fail: bool,
}

/// Runs the example command and reports its outcome on the terminal.
pub(crate) fn run(args: &ExampleArgs) -> ExitCode {
    println!("Running the example command...");

    let message = match run_example(args.fail) {
        Ok(message) => message,
        Err(error) => {
            eprintln!("Error: {error}");
            return ExitCode::Failure;
        }
    };

    println!("{message}");
    ExitCode::Success
}
