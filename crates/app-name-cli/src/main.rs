//! Entry point for the `app` binary.

mod commands;
mod exit_code;

use std::process;

use clap::{Parser, Subcommand};

use crate::commands::example::{self, ExampleArgs};
use crate::exit_code::ExitCode;

/// A CarrNexa Rust CLI.
#[derive(Debug, Parser)]
#[command(name = "app", version, arg_required_else_help = true)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// Subcommands available from the root command.
#[derive(Debug, Subcommand)]
enum Command {
    /// Run the bundled example command.
    Example(ExampleArgs),
}

fn report_parse_error(error: &clap::Error) -> ExitCode {
    // Printing only fails when the terminal is gone, which leaves nowhere to report the failure
    let _ = error.print();

    // Help and version requests arrive as clap errors but are successful outcomes
    if !error.use_stderr() {
        return ExitCode::Success;
    }

    ExitCode::Usage
}

fn main() -> process::ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) => return report_parse_error(&error).into(),
    };

    let exit_code = match &cli.command {
        Command::Example(args) => example::run(args),
    };
    exit_code.into()
}
