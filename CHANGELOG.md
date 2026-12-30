# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.0.1] - 2026-12-29

### Changed

- Moved the comment rules from the Rust instructions into the Copilot instructions, so they cover configuration and workflow files too, and added that comments only explain what the code doesn't make clear and stay trailing in dense sections when they fit.

## [1.0.0] - 2026-12-28

### Breaking

- Raised the minimum supported Rust version in `Cargo.toml` to 1.101, matching the pinned toolchain CI builds with. It now moves with each toolchain update instead of staying at an older, untested release.

### Added

- Added a Dependabot configuration that opens grouped monthly update pull requests for Cargo dependencies, GitHub Actions, and pre-commit hooks, and monthly updates for the pinned Rust toolchain.
- Added the `allow_attributes` and `allow_attributes_without_reason` clippy lints, so every lint exception uses `#[expect]` with a reason and stale exceptions fail the build once the lint they silence stops firing.
- Added a CI step that fails when `Cargo.lock` is out of date, such as after a version bump without refreshing the lockfile.
- Added comment placement rules to the Rust instructions, covering blank lines before group labels and when to use trailing comments.
- Added a Lint job to CI that runs every pre-commit hook other than the cargo ones, which the Check job already covers, and allowed CI to be started by hand.
- Added an `invisible-characters` pre-commit hook that reports invisible characters and replaces spaces other than the ASCII space in every text file, while allowing tabs, line endings, and emoji sequences.
- Added markdownlint-cli2 to pre-commit, using the same `.markdownlint.jsonc` rules as the VS Code extension and fixing what it can, so only problems that need a person block the commit.
- Added Prettier and taplo pre-commit hooks, so JSON, YAML, and TOML formatting is checked at commit time and not only on save in VS Code.
- Noted in the README that the first commit takes a minute or two while pre-commit downloads Node.js and the hook tools.
- Added a VS Code section to the README covering workspace trust and recommended extensions.
- Added GitHub CLI to the required software for publishing releases.

### Changed

- Expanded the README checklist for new projects to cover resetting `CHANGELOG.md`, the `changes/` fragments, the workspace version, and the core crate's doc comment, with an example of the reset changelog, and to format the code before running the checks.
- Updated the pinned Rust toolchain in `rust-toolchain.toml` to 1.101.0.
- Renamed the `Breaking Changes` changelog heading to `Breaking`, matching the single-word headings of the other categories.
- Changed the README's Checks section to list every check CI runs, including pre-commit and `cargo deny`, and pointed the Copilot instructions at it instead of repeating the commands.
- Changed the hook setup in the README to run `pre-commit install` through `uvx`, so the hooks install without pre-commit on `PATH`.
- Changed VS Code to stop highlighting ambiguous characters in Markdown, so typographic punctuation and math symbols are no longer flagged.
- Changed markdownlint to report undefined shortcut reference links, ignoring task list checkboxes and GitHub alerts such as `[!NOTE]`, and changed VS Code to leave reference link checks to markdownlint.
- Moved the TOML formatting settings from `.vscode/settings.json` into `.taplo.toml`, so VS Code and the taplo hook use the same settings.
- Pinned the Node.js version used by pre-commit hooks to the current LTS release, so a new Node.js prerelease can no longer break hook installs.
- Changed the `cargo fmt` and `cargo clippy` hooks to pre-commit's `unsupported` language, the new name for `system`, and required pre-commit 4.4.0 or later.
- Linked the commit message instructions from the Copilot instructions, so agents follow the same message style as VS Code commit message generation.
- Rewrote the release process for a protected `main`: each release is prepared on a `release/vX.Y.Z` branch and merged through a pull request with a draft GitHub release, and the merge commit is tagged and the draft published only after the branch is confirmed to contain the current `main`.

### Fixed

- Fixed the commit message hook treating numbers in branch names such as `run/2026-12-27` as GitHub issues. It now only recognizes the branch names GitHub and Jira create from an issue, so hand-named branches such as `feature/34-add-v2-api` are no longer prefixed.

### Security

- Pinned the GitHub Actions used by CI to full commit SHAs, so a moved or compromised tag can't change the code CI runs.

[Unreleased]: https://github.com/carrnexa/template-rust-cli/compare/v1.0.1...HEAD
[1.0.1]: https://github.com/carrnexa/template-rust-cli/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/carrnexa/template-rust-cli/releases/tag/v1.0.0
