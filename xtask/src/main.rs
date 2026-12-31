//! Repository automation tasks, run with `cargo xtask <task>`.
//!
//! Most tasks are a fixed list of cargo invocations. `check` runs the same steps as CI, so a clean
//! local run means CI should pass.

mod changelog;
mod git;
mod issue_prefix;

use std::env;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::{self, Command};

use clap::builder::{PossibleValue, TypedValueParser};
use clap::error::ErrorKind;
use clap::{Parser, Subcommand, ValueEnum};

/// Repository automation tasks.
#[derive(Debug, Parser)]
#[command(name = "xtask", arg_required_else_help = true)]
struct Cli {
    #[command(subcommand)]
    task: Task,
}

/// Tasks that can be run with `cargo xtask <task>`.
#[derive(Debug, Subcommand)]
enum Task {
    /// Run every check that CI runs: formatting, lints, tests, and docs.
    Check,

    /// Format all code in place.
    Fmt,

    /// Run clippy with warnings treated as errors.
    Lint,

    /// Run all tests, including doc tests.
    Test,

    /// Build the docs with warnings treated as errors.
    Doc,

    /// Append changelog entries or compile them into a release.
    Changelog {
        #[command(subcommand)]
        action: ChangelogAction,
    },

    /// Run a Git hook. prek runs these as `.pre-commit-config.yaml` configures.
    Hook {
        #[command(subcommand)]
        hook: HookTask,
    },
}

/// Actions available under `cargo xtask changelog`.
#[derive(Debug, Subcommand)]
enum ChangelogAction {
    /// Append an entry to the current branch's changelog fragments.
    Append {
        /// The category the entry belongs to. Any unique prefix works, such as `a` for `added`.
        #[arg(value_parser = CategoryParser)]
        category: changelog::Category,

        /// A single-line entry, with or without the leading `- `.
        #[arg(allow_hyphen_values = true)]
        message: String,
    },

    /// Compile every fragment into a new CHANGELOG.md release section.
    Compile,
}

/// Hooks available under `cargo xtask hook`.
#[derive(Debug, Subcommand)]
enum HookTask {
    /// Prefix a commit message with the issue reference from the branch name.
    IssuePrefix {
        /// The file holding the commit message, which Git passes to the hook.
        message_file: PathBuf,
    },
}

/// Parses a changelog category from its name or any unique prefix.
///
/// clap's built-in enum parser only accepts exact names, so this parser resolves prefixes while
/// still listing every category and its description in `--help`.
#[derive(Debug, Clone, Copy)]
struct CategoryParser;

impl TypedValueParser for CategoryParser {
    type Value = changelog::Category;

    fn parse_ref(
        &self,
        cmd: &clap::Command,
        _arg: Option<&clap::Arg>,
        value: &OsStr,
    ) -> Result<Self::Value, clap::Error> {
        let Some(prefix) = value.to_str() else {
            let error = clap::Error::raw(ErrorKind::InvalidUtf8, "category must be valid UTF-8\n");
            return Err(error.with_cmd(cmd));
        };

        changelog::Category::from_prefix(prefix).map_err(|error| {
            let message = format!("{error}\n");
            clap::Error::raw(ErrorKind::InvalidValue, message).with_cmd(cmd)
        })
    }

    fn possible_values(&self) -> Option<Box<dyn Iterator<Item = PossibleValue> + '_>> {
        let categories = changelog::Category::value_variants();
        let possible_values = categories.iter().filter_map(ValueEnum::to_possible_value);
        Some(Box::new(possible_values))
    }
}

/// A single cargo invocation that makes up part of a task.
struct Step {
    /// A short name shown in progress and summary output.
    label: &'static str,

    /// Arguments passed to cargo.
    args: &'static [&'static str],

    /// Extra environment variables set for this invocation only.
    env: &'static [(&'static str, &'static str)],
}

const FMT_STEP: Step = Step {
    label: "format",
    args: &["fmt", "--all"],
    env: &[],
};

const FMT_CHECK_STEP: Step = Step {
    label: "format check",
    args: &["fmt", "--all", "--check"],
    env: &[],
};

const LINT_STEP: Step = Step {
    label: "lint",
    args: &[
        "clippy",
        "--workspace",
        "--all-targets",
        "--all-features",
        "--",
        "-D",
        "warnings",
    ],
    env: &[],
};

const TEST_STEP: Step = Step {
    label: "test",
    args: &["test", "--workspace"],
    env: &[],
};

const DOC_STEP: Step = Step {
    label: "doc",
    args: &["doc", "--workspace", "--no-deps"],
    env: &[("RUSTDOCFLAGS", "-D warnings")],
};

/// Returns the cargo executable that invoked this task, falling back to `cargo` on the path.
fn cargo_executable() -> OsString {
    match env::var_os("CARGO") {
        Some(cargo) => cargo,
        None => OsString::from("cargo"),
    }
}

/// Runs a single step and returns whether it succeeded.
fn run_step(cargo: &OsString, step: &Step) -> bool {
    println!("xtask: running {}", step.label);

    let status = Command::new(cargo)
        .args(step.args)
        .envs(step.env.iter().copied())
        .status();
    match status {
        Ok(status) => status.success(),
        Err(error) => {
            eprintln!("xtask: failed to start cargo for {}: {error}", step.label);
            false
        }
    }
}

/// Runs the given steps in order and reports which ones failed.
///
/// Every step runs even after a failure so a single run reports every problem at once.
fn run_steps(steps: &[Step]) -> process::ExitCode {
    let cargo = cargo_executable();

    let mut failed_labels = Vec::new();
    for step in steps {
        if !run_step(&cargo, step) {
            failed_labels.push(step.label);
        }
    }

    if !failed_labels.is_empty() {
        eprintln!("xtask: failed steps: {}", failed_labels.join(", "));
        return process::ExitCode::FAILURE;
    }

    println!("xtask: all steps passed");
    process::ExitCode::SUCCESS
}

/// Returns the repository root, which is the parent of the xtask crate.
fn repository_root() -> Option<&'static Path> {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent()
}

/// Appends an entry to the current branch's changelog fragments.
fn run_changelog_append(category: changelog::Category, message: &str) -> process::ExitCode {
    let Some(repository_root) = repository_root() else {
        eprintln!("xtask: could not locate the repository root");
        return process::ExitCode::FAILURE;
    };

    let branch_name = match changelog::read_current_branch(repository_root) {
        Ok(branch_name) => branch_name,
        Err(error) => {
            eprintln!("xtask: {error}");
            return process::ExitCode::FAILURE;
        }
    };

    let fragment_path = match changelog::append_to_branch_fragment(
        repository_root,
        &branch_name,
        category,
        message,
    ) {
        Ok(fragment_path) => fragment_path,
        Err(error) => {
            eprintln!("xtask: {error}");
            return process::ExitCode::FAILURE;
        }
    };

    let relative_path = fragment_path
        .strip_prefix(repository_root)
        .unwrap_or(&fragment_path);
    println!("xtask: appended an entry to {}", relative_path.display());
    process::ExitCode::SUCCESS
}

/// Compiles the changelog for the current workspace version, dated today in the local time zone.
fn run_changelog_compile() -> process::ExitCode {
    // xtask inherits the workspace version, and `cargo xtask` rebuilds it whenever that changes
    let version = env!("CARGO_PKG_VERSION");
    let release_date = jiff::ZonedDateTime::now().date().to_string();

    let Some(repository_root) = repository_root() else {
        eprintln!("xtask: could not locate the repository root");
        return process::ExitCode::FAILURE;
    };

    if let Err(error) = changelog::compile(repository_root, version, &release_date) {
        eprintln!("xtask: {error}");
        return process::ExitCode::FAILURE;
    }

    println!("xtask: compiled changelog fragments into CHANGELOG.md for version {version}");
    process::ExitCode::SUCCESS
}

/// Prefixes a commit message with the issue reference from the branch name.
fn run_issue_prefix(message_file: &Path) -> process::ExitCode {
    let Some(repository_root) = repository_root() else {
        eprintln!("xtask: could not locate the repository root");
        return process::ExitCode::FAILURE;
    };

    if let Err(error) = issue_prefix::run(repository_root, message_file) {
        eprintln!("xtask: {error}");
        return process::ExitCode::FAILURE;
    }

    process::ExitCode::SUCCESS
}

fn main() -> process::ExitCode {
    let cli = Cli::parse();

    match cli.task {
        Task::Check => run_steps(&[FMT_CHECK_STEP, LINT_STEP, TEST_STEP, DOC_STEP]),
        Task::Fmt => run_steps(&[FMT_STEP]),
        Task::Lint => run_steps(&[LINT_STEP]),
        Task::Test => run_steps(&[TEST_STEP]),
        Task::Doc => run_steps(&[DOC_STEP]),
        Task::Changelog {
            action: ChangelogAction::Append { category, message },
        } => run_changelog_append(category, &message),
        Task::Changelog {
            action: ChangelogAction::Compile,
        } => run_changelog_compile(),
        Task::Hook {
            hook: HookTask::IssuePrefix { message_file },
        } => run_issue_prefix(&message_file),
    }
}
