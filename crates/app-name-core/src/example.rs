//! Logic behind the bundled example command.

use thiserror::Error;

/// Errors produced by [`run_example`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ExampleError {
    /// The caller requested a simulated failure.
    #[error("example command failed due to fail option")]
    ForcedFailure,
}

/// Runs the bundled example logic and returns the message to report.
///
/// # Errors
///
/// Returns [`ExampleError::ForcedFailure`] when `should_fail` is `true`.
pub fn run_example(should_fail: bool) -> Result<String, ExampleError> {
    if should_fail {
        return Err(ExampleError::ForcedFailure);
    }

    Ok("Example command completed successfully.".to_owned())
}

#[cfg(test)]
mod tests {
    use super::{ExampleError, run_example};

    #[test]
    fn run_example_succeeds_by_default() {
        let message = run_example(false).unwrap();

        assert!(message.contains("completed successfully"));
    }

    #[test]
    fn run_example_fails_when_requested() {
        assert_eq!(run_example(true), Err(ExampleError::ForcedFailure));
    }
}
