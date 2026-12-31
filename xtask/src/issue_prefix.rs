//! The `hook issue-prefix` task, which prefixes a commit message with the issue reference from the
//! branch name.
//!
//! Only the branch names GitHub and Jira create from an issue are recognized, so numbers elsewhere
//! in a branch name, such as dates or versions, are not mistaken for issue references.

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use thiserror::Error;

use crate::git;

/// The variable prek sets to say where the commit message came from.
const MESSAGE_SOURCE_VARIABLE: &str = "PRE_COMMIT_COMMIT_MSG_SOURCE";

/// Message sources whose messages Git writes itself, which are left unprefixed.
const SKIPPED_MESSAGE_SOURCES: [&str; 2] = ["merge", "squash"];

/// An error from prefixing a commit message.
#[derive(Debug, Error)]
pub(crate) enum IssuePrefixError {
    /// Git could not be run to read the current branch.
    #[error("failed to run git: {source}")]
    Git {
        #[source]
        source: io::Error,
    },

    /// The commit message file could not be read or written.
    #[error("failed to update {}: {source}", path.display())]
    MessageFile {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

/// Returns whether a byte can appear in the project part of a Jira issue key, such as `AB2_X`.
fn is_jira_project_byte(byte: u8) -> bool {
    byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_'
}

/// Returns the issue number at the start of a GitHub issue branch name, such as `34-add-v2-api`.
fn github_issue_number(branch_name: &str) -> Option<&str> {
    let digit_count = branch_name.bytes().take_while(u8::is_ascii_digit).count();
    if digit_count == 0 {
        return None;
    }
    if branch_name.as_bytes().get(digit_count) != Some(&b'-') {
        return None;
    }

    Some(&branch_name[..digit_count])
}

/// Returns the Jira issue key at the start of a text, such as `ABC-123` in `ABC-123-login`.
///
/// The key must be followed by `-` or the end of the text.
fn jira_key_at_start(text: &str) -> Option<&str> {
    let bytes = text.as_bytes();
    let first_byte = bytes.first()?;
    if !first_byte.is_ascii_uppercase() {
        return None;
    }

    let project_length = bytes
        .iter()
        .take_while(|byte| is_jira_project_byte(**byte))
        .count();
    if project_length < 2 {
        return None;
    }
    if bytes.get(project_length) != Some(&b'-') {
        return None;
    }

    let number_start = project_length + 1;
    let number_length = bytes[number_start..]
        .iter()
        .take_while(|byte| byte.is_ascii_digit())
        .count();
    if number_length == 0 {
        return None;
    }

    let key_end = number_start + number_length;
    match bytes.get(key_end) {
        None | Some(b'-') => Some(&text[..key_end]),
        Some(_) => None,
    }
}

/// Returns the Jira issue key from a Jira issue branch name, such as `feature/ABC-7-config`.
///
/// Jira may put one type segment such as `feature/` before the key.
fn jira_issue_key(branch_name: &str) -> Option<&str> {
    if let Some((branch_type, rest)) = branch_name.split_once('/')
        && !branch_type.is_empty()
        && let Some(key) = jira_key_at_start(rest)
    {
        return Some(key);
    }

    jira_key_at_start(branch_name)
}

/// Returns the issue reference for a branch created from a GitHub or Jira issue.
///
/// A GitHub issue number becomes `GH-<number>` rather than `#<number>`, since Git treats lines that
/// start with `#` as comments and can strip them from the message.
pub(crate) fn issue_reference(branch_name: &str) -> Option<String> {
    if let Some(number) = github_issue_number(branch_name) {
        return Some(format!("GH-{number}"));
    }
    if let Some(key) = jira_issue_key(branch_name) {
        return Some(key.to_owned());
    }

    None
}

/// Prefixes the commit message in `message_file` with the current branch's issue reference.
///
/// Leaves the message unchanged when it already starts with the prefix, when the branch has no
/// issue reference, when `HEAD` is detached, or when Git wrote the message for a merge or squash.
///
/// # Errors
///
/// Returns an error if Git cannot be run or the message file cannot be read or written.
pub(crate) fn run(repository_root: &Path, message_file: &Path) -> Result<(), IssuePrefixError> {
    let message_source = env::var(MESSAGE_SOURCE_VARIABLE).unwrap_or_default();
    if SKIPPED_MESSAGE_SOURCES.contains(&message_source.as_str()) {
        return Ok(());
    }

    let branch_name =
        git::current_branch(repository_root).map_err(|source| IssuePrefixError::Git { source })?;
    let Some(branch_name) = branch_name else {
        return Ok(());
    };
    let Some(reference) = issue_reference(&branch_name) else {
        return Ok(());
    };

    let message_file_error = |source| IssuePrefixError::MessageFile {
        path: message_file.to_owned(),
        source,
    };
    let message = fs::read(message_file).map_err(message_file_error)?;
    let prefix = format!("{reference}: ");
    if message.starts_with(prefix.as_bytes()) {
        return Ok(());
    }

    let mut prefixed_message = prefix.into_bytes();
    prefixed_message.extend_from_slice(&message);
    fs::write(message_file, prefixed_message).map_err(message_file_error)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issue_reference_recognizes_only_issue_branch_names() {
        let cases = [
            ("34-add-v2-api", Some("GH-34")),
            ("34-2fa-support", Some("GH-34")),
            ("ABC-123-login", Some("ABC-123")),
            ("feature/ABC-7-config", Some("ABC-7")),
            ("bugfix/AB2_X-15-crash", Some("AB2_X-15")),
            ("ABC-123", Some("ABC-123")),
            ("main", None),
            ("run/2026-12-27", None),
            ("feature/34-add-v2-api", None),
            ("fix/34", None),
            ("feature/add-v2-api", None),
            ("release/v1.6.0", None),
            ("fix/oauth2-ABC-123", None),
            ("fix/abc-123-login", None),
            ("team/feature/ABC-7-config", None),
            ("dependabot/cargo/thiserror-2.0.24", None),
        ];

        for (branch_name, expected) in cases {
            let reference = issue_reference(branch_name);
            assert_eq!(reference.as_deref(), expected, "branch {branch_name}");
        }
    }
}
