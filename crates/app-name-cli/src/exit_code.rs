//! Process exit codes returned by the CLI.

use std::process;

/// Enumeration of exit codes for the CLI application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum ExitCode {
    /// The command completed successfully.
    Success = 0,

    /// The command ran but did not complete successfully.
    Failure = 1,

    /// The command was invoked incorrectly, such as with unknown arguments.
    Usage = 2,
}

impl From<ExitCode> for process::ExitCode {
    fn from(exit_code: ExitCode) -> Self {
        Self::from(exit_code as u8)
    }
}
