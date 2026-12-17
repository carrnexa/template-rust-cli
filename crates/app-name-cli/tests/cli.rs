//! Smoke tests that run the compiled `app` binary.

use std::process::{Command, Output};

const ENTRY_MESSAGE_FRAGMENT: &str = "Running the example command";
// Clap drops the trailing period from doc-comment descriptions
const HELP_OUTPUT_FRAGMENTS: [&str; 3] = ["Usage:", "A CarrNexa Rust CLI", "example"];

fn run_app(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_app"))
        .args(args)
        .output()
        .expect("failed to run the app binary")
}

fn assert_shows_help(output_text: &str) {
    for fragment in HELP_OUTPUT_FRAGMENTS {
        assert!(
            output_text.contains(fragment),
            "missing {fragment:?} in help output:\n{output_text}"
        );
    }
}

#[test]
fn main_shows_help_without_args() {
    let output = run_app(&[]);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert_eq!(output.status.code(), Some(2));
    assert_shows_help(&stderr);
}

#[test]
fn main_shows_help_with_help_flags() {
    for flag in ["--help", "-h"] {
        let output = run_app(&[flag]);
        let stdout = String::from_utf8_lossy(&output.stdout);

        assert_eq!(output.status.code(), Some(0));
        assert_shows_help(&stdout);
    }
}

#[test]
fn example_command_succeeds_with_no_flags() {
    let output = run_app(&["example"]);
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert_eq!(output.status.code(), Some(0));
    assert!(stdout.contains(ENTRY_MESSAGE_FRAGMENT));
    assert!(stdout.contains("completed successfully"));
}

#[test]
fn example_command_fails_with_fail_flags() {
    for flag in ["--fail", "-f"] {
        let output = run_app(&["example", flag]);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert_eq!(output.status.code(), Some(1));
        assert!(stdout.contains(ENTRY_MESSAGE_FRAGMENT));
        assert!(stderr.contains("failed"));
    }
}

#[test]
fn unknown_argument_is_a_usage_error() {
    let output = run_app(&["--not-a-real-flag"]);

    assert_eq!(output.status.code(), Some(2));
}
