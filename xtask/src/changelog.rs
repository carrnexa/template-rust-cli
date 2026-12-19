//! Manages the changelog fragments under `changes/`.
//!
//! Appending records an entry for the current branch, and compiling turns every fragment into a new
//! `CHANGELOG.md` release section.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use clap::ValueEnum;
use thiserror::Error;

const UNRELEASED_HEADING: &str = "## [Unreleased]";
const UNRELEASED_LINK_PREFIX: &str = "[Unreleased]: ";
const ENTRY_PREFIX: &str = "- ";

/// A changelog category, declared in the order categories appear in a release.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum Category {
    /// Incompatible API, CLI flag, or configuration changes.
    Breaking,

    /// New user-facing features or CLI commands.
    Added,

    /// Changes to existing functionality that remain backward compatible.
    Changed,

    /// Features or flags that will be removed in a future version.
    Deprecated,

    /// Features or flags that have been removed.
    Removed,

    /// Bug fixes.
    Fixed,

    /// Vulnerability fixes and security updates.
    Security,
}

impl Category {
    /// Every category, in release order.
    pub(crate) const ALL: [Self; 7] = [
        Self::Breaking,
        Self::Added,
        Self::Changed,
        Self::Deprecated,
        Self::Removed,
        Self::Fixed,
        Self::Security,
    ];

    /// Returns the fragment file stem for this category, such as `added`.
    pub(crate) fn stem(self) -> &'static str {
        match self {
            Self::Breaking => "breaking",
            Self::Added => "added",
            Self::Changed => "changed",
            Self::Deprecated => "deprecated",
            Self::Removed => "removed",
            Self::Fixed => "fixed",
            Self::Security => "security",
        }
    }

    /// Returns the `CHANGELOG.md` heading for this category.
    pub(crate) fn heading(self) -> &'static str {
        match self {
            Self::Breaking => "Breaking Changes",
            Self::Added => "Added",
            Self::Changed => "Changed",
            Self::Deprecated => "Deprecated",
            Self::Removed => "Removed",
            Self::Fixed => "Fixed",
            Self::Security => "Security",
        }
    }

    /// Returns the category whose fragment file stem matches, if any.
    pub(crate) fn from_stem(stem: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|category| category.stem() == stem)
    }

    /// Returns the category named by a full stem or any unique prefix, such as `a` for `added`.
    ///
    /// # Errors
    ///
    /// Returns an error if the prefix matches no category or more than one.
    pub(crate) fn from_prefix(prefix: &str) -> Result<Self, ChangelogError> {
        let stems = Self::ALL.map(Self::stem);
        let stem = resolve_category_prefix(prefix, &stems)?;

        let Some(category) = Self::from_stem(stem) else {
            return Err(unmatched_category(prefix, &stems));
        };
        Ok(category)
    }

    /// Returns this category's position in release order, used to index [`EntriesByCategory`].
    fn index(self) -> usize {
        self as usize
    }
}

/// Entries for each category, indexed by [`Category::index`].
pub(crate) type EntriesByCategory = [Vec<String>; Category::ALL.len()];

/// Errors produced while adding or compiling changelog entries.
#[derive(Debug, Error)]
pub(crate) enum ChangelogError {
    /// An entry to add is blank.
    #[error("entries cannot be empty")]
    EmptyEntry,

    /// An entry to add spans more than one line.
    #[error("entries must be a single line")]
    MultilineEntry,

    /// `HEAD` is detached, so there is no branch to add an entry for.
    #[error("not on a branch, so there is no fragment directory to add to")]
    NotOnBranch,

    /// Git could not be run to read the current branch.
    #[error("failed to run git: {source}")]
    Git {
        #[source]
        source: io::Error,
    },

    /// A non-blank fragment line is not a `- ` bullet.
    #[error("{location}: entries must be single `- ` bullet lines")]
    InvalidEntry { location: String },

    /// A fragment file does not have the `.md` extension.
    #[error("{path}: fragment files must be Markdown files")]
    NotMarkdown { path: String },

    /// A category argument matches no category.
    #[error("{prefix:?} does not match a category, expected one of {expected}")]
    UnmatchedCategory { prefix: String, expected: String },

    /// A category argument is a prefix of more than one category.
    #[error("{prefix:?} could mean {candidates}, so type more of the name")]
    AmbiguousCategory { prefix: String, candidates: String },

    /// A fragment file name does not match a known category.
    #[error("{path}: unknown category, expected {expected}")]
    UnknownCategory { path: String, expected: String },

    /// No fragment contains any entries.
    #[error("no changelog fragments found under changes/")]
    NoFragments,

    /// The changelog already has a section for the version being released.
    #[error("CHANGELOG.md already has a section for version {0}")]
    DuplicateVersion(String),

    /// The changelog has no `## [Unreleased]` heading to insert below.
    #[error("CHANGELOG.md has no `## [Unreleased]` heading")]
    MissingUnreleasedHeading,

    /// The changelog has no `[Unreleased]:` comparison link.
    #[error("CHANGELOG.md has no `[Unreleased]:` link")]
    MissingUnreleasedLink,

    /// The `[Unreleased]:` link is neither a compare link nor a commits link.
    #[error("unrecognized Unreleased link: {0}")]
    UnrecognizedUnreleasedLink(String),

    /// A file or directory could not be read or written.
    #[error("{path}: {source}")]
    Io {
        path: String,
        #[source]
        source: io::Error,
    },
}

/// Builds the error for a category argument that matches no stem.
fn unmatched_category(prefix: &str, stems: &[&str]) -> ChangelogError {
    ChangelogError::UnmatchedCategory {
        prefix: prefix.to_owned(),
        expected: stems.join(", "),
    }
}

/// Resolves a category name or prefix against the given stems.
///
/// An exact, case-insensitive match always wins, so a category whose name is a prefix of another
/// stays reachable. Otherwise the prefix must match exactly one stem.
///
/// # Errors
///
/// Returns [`ChangelogError::UnmatchedCategory`] if nothing matches, or
/// [`ChangelogError::AmbiguousCategory`] if more than one stem starts with the prefix.
pub(crate) fn resolve_category_prefix<'a>(
    prefix: &str,
    stems: &[&'a str],
) -> Result<&'a str, ChangelogError> {
    let normalized_prefix = prefix.trim().to_lowercase();
    if normalized_prefix.is_empty() {
        return Err(unmatched_category(prefix, stems));
    }

    if let Some(stem) = stems.iter().find(|stem| **stem == normalized_prefix) {
        return Ok(stem);
    }

    let matching_stems: Vec<&'a str> = stems
        .iter()
        .copied()
        .filter(|stem| stem.starts_with(&normalized_prefix))
        .collect();

    match matching_stems.as_slice() {
        [stem] => Ok(stem),
        [] => Err(unmatched_category(prefix, stems)),
        _ => Err(ChangelogError::AmbiguousCategory {
            prefix: prefix.to_owned(),
            candidates: matching_stems.join(" or "),
        }),
    }
}

/// Returns the fragment directory name for a branch, replacing `/` with `-`.
pub(crate) fn fragment_dir_name(branch_name: &str) -> String {
    branch_name.replace('/', "-")
}

/// Formats a message as a single `- ` bullet entry.
///
/// # Errors
///
/// Returns [`ChangelogError::EmptyEntry`] if the message is blank, or
/// [`ChangelogError::MultilineEntry`] if it spans more than one line.
pub(crate) fn format_entry(message: &str) -> Result<String, ChangelogError> {
    let stripped_message = message.trim();
    if stripped_message.is_empty() {
        return Err(ChangelogError::EmptyEntry);
    }

    if stripped_message.contains('\n') {
        return Err(ChangelogError::MultilineEntry);
    }

    if stripped_message.starts_with(ENTRY_PREFIX) {
        return Ok(stripped_message.to_owned());
    }

    Ok(format!("{ENTRY_PREFIX}{stripped_message}"))
}

/// Appends an entry to the text of a fragment file, which may be empty.
///
/// The returned text always ends with a newline.
pub(crate) fn append_entry(fragment_text: &str, entry: &str) -> String {
    if fragment_text.is_empty() {
        return format!("{entry}\n");
    }

    // A file without a trailing newline would otherwise merge its last entry with the new one
    if !fragment_text.ends_with('\n') {
        return format!("{fragment_text}\n{entry}\n");
    }

    format!("{fragment_text}{entry}\n")
}

/// Parses the bullet entries from the text of a single fragment file.
///
/// # Errors
///
/// Returns [`ChangelogError::InvalidEntry`] if a non-blank line is not a `- ` bullet.
pub(crate) fn parse_fragment_entries(
    fragment_text: &str,
    fragment_name: &str,
) -> Result<Vec<String>, ChangelogError> {
    let mut entries = Vec::new();
    for (line_index, line) in fragment_text.lines().enumerate() {
        let stripped_line = line.trim();
        if stripped_line.is_empty() {
            continue;
        }

        if !stripped_line.starts_with(ENTRY_PREFIX) {
            let line_number = line_index + 1;
            let location = format!("{fragment_name}:{line_number}");
            return Err(ChangelogError::InvalidEntry { location });
        }

        entries.push(stripped_line.to_owned());
    }

    Ok(entries)
}

/// Renders the lines of a release section, skipping categories without entries.
///
/// The returned lines start with the version heading and have no trailing blank line.
pub(crate) fn render_release_section(
    version: &str,
    release_date: &str,
    entries_by_category: &EntriesByCategory,
) -> Vec<String> {
    let mut section_lines = vec![format!("## [{version}] - {release_date}")];
    for category in Category::ALL {
        let category_entries = &entries_by_category[category.index()];
        if category_entries.is_empty() {
            continue;
        }

        section_lines.push(String::new());
        section_lines.push(format!("### {}", category.heading()));
        section_lines.push(String::new());
        section_lines.extend(category_entries.iter().cloned());
    }

    section_lines
}

/// Builds the updated `[Unreleased]:` link and the new version link.
///
/// # Errors
///
/// Returns [`ChangelogError::UnrecognizedUnreleasedLink`] if the link is neither a compare link
/// ending in `...HEAD` nor a commits link.
pub(crate) fn build_release_links(
    unreleased_url: &str,
    version: &str,
) -> Result<(String, String), ChangelogError> {
    let new_tag = format!("v{version}");

    // An existing release compares against its previous tag
    if let Some((repository_url, comparison)) = unreleased_url.split_once("/compare/") {
        let Some(previous_tag) = comparison.strip_suffix("...HEAD") else {
            return Err(ChangelogError::UnrecognizedUnreleasedLink(
                unreleased_url.to_owned(),
            ));
        };

        let unreleased_link =
            format!("{UNRELEASED_LINK_PREFIX}{repository_url}/compare/{new_tag}...HEAD");
        let version_link =
            format!("[{version}]: {repository_url}/compare/{previous_tag}...{new_tag}");
        return Ok((unreleased_link, version_link));
    }

    // The first release has no previous tag, so the Unreleased link points at the branch history
    if let Some((repository_url, _)) = unreleased_url.split_once("/commits/") {
        let unreleased_link =
            format!("{UNRELEASED_LINK_PREFIX}{repository_url}/compare/{new_tag}...HEAD");
        let version_link = format!("[{version}]: {repository_url}/releases/tag/{new_tag}");
        return Ok((unreleased_link, version_link));
    }

    Err(ChangelogError::UnrecognizedUnreleasedLink(
        unreleased_url.to_owned(),
    ))
}

/// Inserts a release section below the `## [Unreleased]` heading and updates the comparison links.
///
/// # Errors
///
/// Returns an error if the version already has a section, the changelog is missing the
/// `## [Unreleased]` heading or `[Unreleased]:` link, or the link is not in a recognized format.
pub(crate) fn insert_release(
    changelog_text: &str,
    version: &str,
    release_date: &str,
    entries_by_category: &EntriesByCategory,
) -> Result<String, ChangelogError> {
    let mut changelog_lines: Vec<String> = changelog_text.lines().map(str::to_owned).collect();

    let version_heading_prefix = format!("## [{version}]");
    let has_version_section = changelog_lines
        .iter()
        .any(|line| line.starts_with(&version_heading_prefix));
    if has_version_section {
        return Err(ChangelogError::DuplicateVersion(version.to_owned()));
    }

    let has_unreleased_heading = changelog_lines
        .iter()
        .any(|line| line == UNRELEASED_HEADING);
    if !has_unreleased_heading {
        return Err(ChangelogError::MissingUnreleasedHeading);
    }

    let mut unreleased_link_location: Option<(usize, String)> = None;
    for (line_index, line) in changelog_lines.iter().enumerate() {
        if let Some(unreleased_url) = line.strip_prefix(UNRELEASED_LINK_PREFIX) {
            unreleased_link_location = Some((line_index, unreleased_url.to_owned()));
            break;
        }
    }

    let Some((link_index, unreleased_url)) = unreleased_link_location else {
        return Err(ChangelogError::MissingUnreleasedLink);
    };

    let (unreleased_link, version_link) = build_release_links(&unreleased_url, version)?;
    changelog_lines[link_index] = unreleased_link;
    changelog_lines.insert(link_index + 1, version_link);

    // The new section goes directly below the Unreleased heading, above the previous release
    let Some(heading_index) = changelog_lines
        .iter()
        .position(|line| line == UNRELEASED_HEADING)
    else {
        return Err(ChangelogError::MissingUnreleasedHeading);
    };
    let lines_after_heading = changelog_lines.split_off(heading_index + 1);
    let section_lines = render_release_section(version, release_date, entries_by_category);
    changelog_lines.push(String::new());
    changelog_lines.extend(section_lines);
    changelog_lines.extend(lines_after_heading);

    let mut updated_changelog = changelog_lines.join("\n");
    updated_changelog.push('\n');
    Ok(updated_changelog)
}

/// Returns a closure that wraps an I/O error with the path it occurred on.
fn io_error(path: &Path) -> impl FnOnce(io::Error) -> ChangelogError {
    let path = path.display().to_string();
    move |source| ChangelogError::Io { path, source }
}

/// Returns the entries of a directory sorted by path.
fn sorted_dir_entries(dir: &Path) -> Result<Vec<PathBuf>, ChangelogError> {
    let read_dir = fs::read_dir(dir).map_err(io_error(dir))?;

    let mut paths = Vec::new();
    for dir_entry in read_dir {
        let dir_entry = dir_entry.map_err(io_error(dir))?;
        paths.push(dir_entry.path());
    }

    paths.sort();
    Ok(paths)
}

/// Reads the name of the branch that is currently checked out.
///
/// # Errors
///
/// Returns [`ChangelogError::NotOnBranch`] if `HEAD` is detached, or [`ChangelogError::Git`] if
/// git could not be run.
pub(crate) fn read_current_branch(repository_root: &Path) -> Result<String, ChangelogError> {
    let git_output = Command::new("git")
        .args(["symbolic-ref", "--short", "-q", "HEAD"])
        .current_dir(repository_root)
        .output()
        .map_err(|source| ChangelogError::Git { source })?;
    if !git_output.status.success() {
        return Err(ChangelogError::NotOnBranch);
    }

    let branch_name = String::from_utf8_lossy(&git_output.stdout)
        .trim()
        .to_owned();
    if branch_name.is_empty() {
        return Err(ChangelogError::NotOnBranch);
    }

    Ok(branch_name)
}

/// Adds an entry to a branch's fragment file, creating the directory and file as needed.
///
/// Returns the path of the fragment file the entry was added to.
///
/// # Errors
///
/// Returns an error if the message is not a single non-empty line, or a file cannot be read or
/// written.
pub(crate) fn append_to_branch_fragment(
    repository_root: &Path,
    branch_name: &str,
    category: Category,
    message: &str,
) -> Result<PathBuf, ChangelogError> {
    let entry = format_entry(message)?;

    let branch_dir_name = fragment_dir_name(branch_name);
    let fragment_dir = repository_root.join("changes").join(branch_dir_name);
    fs::create_dir_all(&fragment_dir).map_err(io_error(&fragment_dir))?;
    let fragment_path = fragment_dir.join(format!("{}.md", category.stem()));

    let mut fragment_text = String::new();
    if fragment_path.exists() {
        fragment_text = fs::read_to_string(&fragment_path).map_err(io_error(&fragment_path))?;
    }

    let updated_fragment = append_entry(&fragment_text, &entry);
    fs::write(&fragment_path, updated_fragment).map_err(io_error(&fragment_path))?;

    Ok(fragment_path)
}

/// Reads every fragment under the changes directory.
///
/// Returns the entries for each category and the fragment directories that were read.
///
/// # Errors
///
/// Returns an error if a directory cannot be read, or a fragment file is not Markdown, has an
/// unknown category, or contains an invalid entry.
pub(crate) fn read_fragments(
    changes_dir: &Path,
) -> Result<(EntriesByCategory, Vec<PathBuf>), ChangelogError> {
    let mut entries_by_category = EntriesByCategory::default();
    let mut fragment_dirs = Vec::new();

    // Sorting by branch directory keeps the output deterministic across platforms
    for fragment_dir in sorted_dir_entries(changes_dir)? {
        if !fragment_dir.is_dir() {
            continue;
        }

        for fragment_path in sorted_dir_entries(&fragment_dir)? {
            let fragment_name = fragment_path.display().to_string();

            let is_markdown = fragment_path
                .extension()
                .is_some_and(|extension| extension == "md");
            if !is_markdown {
                return Err(ChangelogError::NotMarkdown {
                    path: fragment_name,
                });
            }

            let stem = fragment_path
                .file_stem()
                .and_then(OsStr::to_str)
                .unwrap_or_default();
            let Some(category) = Category::from_stem(stem) else {
                let expected = Category::ALL.map(Category::stem).join(", ");
                return Err(ChangelogError::UnknownCategory {
                    path: fragment_name,
                    expected,
                });
            };

            let fragment_text =
                fs::read_to_string(&fragment_path).map_err(io_error(&fragment_path))?;
            let fragment_entries = parse_fragment_entries(&fragment_text, &fragment_name)?;
            entries_by_category[category.index()].extend(fragment_entries);
        }

        fragment_dirs.push(fragment_dir);
    }

    Ok((entries_by_category, fragment_dirs))
}

/// Compiles the fragments into `CHANGELOG.md` and deletes them once the changelog is written.
///
/// # Errors
///
/// Returns an error if there are no fragments, any input is not in the expected format, or a file
/// cannot be read, written, or deleted.
pub(crate) fn compile(
    repository_root: &Path,
    version: &str,
    release_date: &str,
) -> Result<(), ChangelogError> {
    let changes_dir = repository_root.join("changes");
    let (entries_by_category, fragment_dirs) = read_fragments(&changes_dir)?;

    let entry_count: usize = entries_by_category.iter().map(Vec::len).sum();
    if entry_count == 0 {
        return Err(ChangelogError::NoFragments);
    }

    let changelog_path = repository_root.join("CHANGELOG.md");
    let changelog_text = fs::read_to_string(&changelog_path).map_err(io_error(&changelog_path))?;
    let updated_changelog =
        insert_release(&changelog_text, version, release_date, &entries_by_category)?;
    fs::write(&changelog_path, updated_changelog).map_err(io_error(&changelog_path))?;

    for fragment_dir in &fragment_dirs {
        fs::remove_dir_all(fragment_dir).map_err(io_error(fragment_dir))?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::{
        Category, ChangelogError, EntriesByCategory, append_entry, append_to_branch_fragment,
        compile, format_entry, insert_release, parse_fragment_entries, read_fragments,
        resolve_category_prefix,
    };

    const RELEASE_DATE: &str = "2026-12-15";
    const REPOSITORY_URL: &str = "https://github.com/carrnexa/example";

    fn existing_changelog() -> String {
        let lines = [
            "# Changelog".to_owned(),
            String::new(),
            "## [Unreleased]".to_owned(),
            String::new(),
            "## [1.0.0] - 2026-01-01".to_owned(),
            String::new(),
            "### Added".to_owned(),
            String::new(),
            "- Added the first feature.".to_owned(),
            String::new(),
            format!("[Unreleased]: {REPOSITORY_URL}/compare/v1.0.0...HEAD"),
            format!("[1.0.0]: {REPOSITORY_URL}/releases/tag/v1.0.0"),
        ];
        lines.join("\n") + "\n"
    }

    fn first_release_changelog() -> String {
        let lines = [
            "# Changelog".to_owned(),
            String::new(),
            "## [Unreleased]".to_owned(),
            String::new(),
            format!("[Unreleased]: {REPOSITORY_URL}/commits/main"),
        ];
        lines.join("\n") + "\n"
    }

    fn entries(category_entries: &[(Category, &str)]) -> EntriesByCategory {
        let mut entries_by_category = EntriesByCategory::default();
        for (category, entry) in category_entries {
            entries_by_category[category.index()].push((*entry).to_owned());
        }

        entries_by_category
    }

    fn write_file(path: &Path, contents: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    #[test]
    fn category_indices_follow_release_order() {
        for (position, category) in Category::ALL.into_iter().enumerate() {
            assert_eq!(category.index(), position, "{category:?} is out of order");
            assert_eq!(Category::from_stem(category.stem()), Some(category));
        }
    }

    #[test]
    fn every_category_has_a_unique_single_letter_shortcut() {
        for category in Category::ALL {
            let shortcut = &category.stem()[..1];
            assert_eq!(
                Category::from_prefix(shortcut).unwrap(),
                category,
                "{shortcut:?}"
            );
        }
    }

    #[test]
    fn from_prefix_accepts_names_and_prefixes_in_any_case() {
        for prefix in ["added", "add", "a", "ADD", " a "] {
            assert_eq!(
                Category::from_prefix(prefix).unwrap(),
                Category::Added,
                "{prefix:?}"
            );
        }
    }

    #[test]
    fn from_prefix_rejects_unknown_and_empty_prefixes() {
        for prefix in ["improved", "addedx", ""] {
            let result = Category::from_prefix(prefix);
            assert!(
                matches!(result, Err(ChangelogError::UnmatchedCategory { .. })),
                "{prefix:?}"
            );
        }
    }

    #[test]
    fn resolve_category_prefix_rejects_ambiguous_prefixes_but_prefers_exact_names() {
        let stems = ["deprecated", "documentation", "doc", "docs"];

        let ambiguous_result = resolve_category_prefix("d", &stems);
        let exact_result = resolve_category_prefix("doc", &stems);

        assert!(matches!(
            ambiguous_result,
            Err(ChangelogError::AmbiguousCategory { candidates, .. })
                if candidates == "deprecated or documentation or doc or docs"
        ));
        assert_eq!(exact_result.unwrap(), "doc");
    }

    #[test]
    fn format_entry_adds_exactly_one_prefix() {
        for message in ["Added a flag.", "- Added a flag.", "  Added a flag.  "] {
            assert_eq!(
                format_entry(message).unwrap(),
                "- Added a flag.",
                "{message:?}"
            );
        }
    }

    #[test]
    fn format_entry_rejects_invalid_messages() {
        assert!(matches!(
            format_entry("   "),
            Err(ChangelogError::EmptyEntry)
        ));
        assert!(matches!(
            format_entry("Added a flag.\nAdded another flag."),
            Err(ChangelogError::MultilineEntry)
        ));
    }

    #[test]
    fn append_entry_restores_missing_trailing_newline() {
        let updated_fragment = append_entry("- Added a flag.", "- Added another flag.");

        assert_eq!(updated_fragment, "- Added a flag.\n- Added another flag.\n");
    }

    #[test]
    fn append_to_branch_fragment_creates_fragment_then_appends() {
        let repository_root = tempfile::tempdir().unwrap();

        append_to_branch_fragment(
            repository_root.path(),
            "feature/34-auth",
            Category::Added,
            "Added a flag.",
        )
        .unwrap();
        let fragment_path = append_to_branch_fragment(
            repository_root.path(),
            "feature/34-auth",
            Category::Added,
            "- Added another.",
        )
        .unwrap();

        let fragment_text = fs::read_to_string(&fragment_path).unwrap();
        let expected_path = repository_root
            .path()
            .join("changes/feature-34-auth/added.md");
        assert_eq!(fragment_path, expected_path);
        assert_eq!(fragment_text, "- Added a flag.\n- Added another.\n");
    }

    #[test]
    fn parse_fragment_entries_rejects_non_bullet_lines() {
        let result = parse_fragment_entries("- Added a flag.\nAdded another flag.\n", "added.md");

        assert!(matches!(
            result,
            Err(ChangelogError::InvalidEntry { location }) if location == "added.md:2"
        ));
    }

    #[test]
    fn insert_release_orders_categories_and_skips_empty_ones() {
        let entries_by_category = entries(&[
            (Category::Fixed, "- Fixed a crash."),
            (Category::Breaking, "- Removed the `--legacy` flag."),
        ]);

        let updated_changelog = insert_release(
            &existing_changelog(),
            "1.1.0",
            RELEASE_DATE,
            &entries_by_category,
        )
        .unwrap();

        let expected_section = [
            "## [Unreleased]",
            "",
            "## [1.1.0] - 2026-12-15",
            "",
            "### Breaking Changes",
            "",
            "- Removed the `--legacy` flag.",
            "",
            "### Fixed",
            "",
            "- Fixed a crash.",
            "",
            "## [1.0.0] - 2026-01-01",
        ]
        .join("\n");
        assert!(
            updated_changelog.contains(&expected_section),
            "{updated_changelog}"
        );
        assert!(!updated_changelog.contains("### Changed"));
    }

    #[test]
    fn insert_release_compares_against_previous_release() {
        let entries_by_category = entries(&[(Category::Added, "- Added a flag.")]);

        let updated_changelog = insert_release(
            &existing_changelog(),
            "1.1.0",
            RELEASE_DATE,
            &entries_by_category,
        )
        .unwrap();

        let expected_links = [
            format!("[Unreleased]: {REPOSITORY_URL}/compare/v1.1.0...HEAD"),
            format!("[1.1.0]: {REPOSITORY_URL}/compare/v1.0.0...v1.1.0"),
            format!("[1.0.0]: {REPOSITORY_URL}/releases/tag/v1.0.0"),
        ]
        .join("\n");
        assert!(
            updated_changelog.ends_with(&(expected_links + "\n")),
            "{updated_changelog}"
        );
    }

    #[test]
    fn insert_release_links_first_release_to_its_tag() {
        let entries_by_category = entries(&[(Category::Added, "- Added the CLI.")]);

        let updated_changelog = insert_release(
            &first_release_changelog(),
            "0.1.0",
            RELEASE_DATE,
            &entries_by_category,
        )
        .unwrap();

        let expected_links = [
            format!("[Unreleased]: {REPOSITORY_URL}/compare/v0.1.0...HEAD"),
            format!("[0.1.0]: {REPOSITORY_URL}/releases/tag/v0.1.0"),
        ]
        .join("\n");
        assert!(
            updated_changelog.ends_with(&(expected_links + "\n")),
            "{updated_changelog}"
        );
    }

    #[test]
    fn insert_release_rejects_existing_version() {
        let entries_by_category = entries(&[(Category::Added, "- Added a flag.")]);

        let result = insert_release(
            &existing_changelog(),
            "1.0.0",
            RELEASE_DATE,
            &entries_by_category,
        );

        assert!(matches!(
            result,
            Err(ChangelogError::DuplicateVersion(version)) if version == "1.0.0"
        ));
    }

    #[test]
    fn insert_release_rejects_missing_unreleased_link() {
        let changelog_without_links = "# Changelog\n\n## [Unreleased]\n";
        let entries_by_category = entries(&[(Category::Added, "- Added a flag.")]);

        let result = insert_release(
            changelog_without_links,
            "0.1.0",
            RELEASE_DATE,
            &entries_by_category,
        );

        assert!(matches!(result, Err(ChangelogError::MissingUnreleasedLink)));
    }

    #[test]
    fn read_fragments_rejects_unknown_categories() {
        let changes_dir = tempfile::tempdir().unwrap();
        let fragment_path = changes_dir.path().join("feature-config/improved.md");
        write_file(&fragment_path, "- Improved something.\n");

        let result = read_fragments(changes_dir.path());

        assert!(matches!(
            result,
            Err(ChangelogError::UnknownCategory { .. })
        ));
    }

    #[test]
    fn compile_writes_release_and_deletes_fragments() {
        let repository_root = tempfile::tempdir().unwrap();
        let changelog_path = repository_root.path().join("CHANGELOG.md");
        let changes_dir = repository_root.path().join("changes");
        write_file(&changelog_path, &existing_changelog());
        write_file(&changes_dir.join(".gitkeep"), "");
        write_file(&changes_dir.join("feature-b/added.md"), "- Added b.\n");
        write_file(&changes_dir.join("feature-a/added.md"), "- Added a.\n");

        compile(repository_root.path(), "1.1.0", RELEASE_DATE).unwrap();

        let changelog_text = fs::read_to_string(&changelog_path).unwrap();
        let expected_section = "## [1.1.0] - 2026-12-15\n\n### Added\n\n- Added a.\n- Added b.\n";
        let remaining_entries: Vec<String> = fs::read_dir(&changes_dir)
            .unwrap()
            .map(|dir_entry| {
                dir_entry
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        assert!(
            changelog_text.contains(expected_section),
            "{changelog_text}"
        );
        assert_eq!(remaining_entries, vec![".gitkeep".to_owned()]);
    }

    #[test]
    fn compile_rejects_missing_fragments() {
        let repository_root = tempfile::tempdir().unwrap();
        write_file(
            &repository_root.path().join("CHANGELOG.md"),
            &existing_changelog(),
        );
        write_file(&repository_root.path().join("changes/.gitkeep"), "");

        let result = compile(repository_root.path(), "1.1.0", RELEASE_DATE);

        assert!(matches!(result, Err(ChangelogError::NoFragments)));
    }
}
