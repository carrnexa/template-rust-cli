//! Reads repository state from Git.

use std::io;
use std::path::Path;
use std::process::Command;

/// Reads the name of the branch that is currently checked out, or `None` when `HEAD` is detached.
///
/// # Errors
///
/// Returns an error if Git could not be run.
pub(crate) fn current_branch(repository_root: &Path) -> io::Result<Option<String>> {
    let git_output = Command::new("git")
        .args(["symbolic-ref", "--short", "-q", "HEAD"])
        .current_dir(repository_root)
        .output()?;
    if !git_output.status.success() {
        return Ok(None);
    }

    let branch_name = String::from_utf8_lossy(&git_output.stdout)
        .trim()
        .to_owned();
    if branch_name.is_empty() {
        return Ok(None);
    }

    Ok(Some(branch_name))
}
