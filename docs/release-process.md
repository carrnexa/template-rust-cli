# Release Process

This document covers how to publish a new version of this project. Releases are cut from `main` and identified by a version tag. Prototypes and internal tools don't need releases or a changelog, so start following this process with the first version that other people will use.

## Versioning

This project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html). The version is defined once in `[workspace.package]` in the root [Cargo.toml](../Cargo.toml), and every crate inherits it. Choose the next version based on the changes since the last release:

| Bump | When to Use |
| - | - |
| Patch | Backward-compatible bug fixes and small documentation-only updates |
| Minor | Backward-compatible features or meaningful behavior improvements |
| Major | Breaking changes that require users to adjust how they use the project |

## Changelog Fragments

Changes that should appear in the release notes are recorded as fragments under `changes/` during development instead of being written into `CHANGELOG.md` directly. This keeps parallel branches from conflicting in `CHANGELOG.md` and keeps each note next to the change that introduced it.

Each branch gets its own directory named after the branch, with `/` replaced by `-`. Inside it, each category has its own file, and each entry is a single `-` bullet line.

```text
changes/
    fix-34-auth-fails-on-azure/
        fixed.md
    feature-package-config/
        added.md
        changed.md
```

The following categories are available, listed in the order they appear in `CHANGELOG.md`:

| File | Heading | Purpose |
| - | - | - |
| `breaking.md` | Breaking | Incompatible API, CLI flag, or configuration changes |
| `added.md` | Added | New user-facing features or CLI commands |
| `changed.md` | Changed | Changes to existing functionality that remain backward compatible |
| `deprecated.md` | Deprecated | Features or flags that will be removed in a future version |
| `removed.md` | Removed | Features or flags that have been removed |
| `fixed.md` | Fixed | Bug fixes |
| `security.md` | Security | Vulnerability fixes and security updates |

Write each entry as a single past-tense sentence from the user's point of view, and use backticks for commands, flags, and code identifiers. To add one for the current branch, pass its category and text to the changelog task:

```bash
cargo xtask changelog append added 'Added an `--output-format` option to the root command for JSON and YAML output.'
```

The task creates the branch's directory and category file as needed and adds the leading `-` bullet if it's missing. The category accepts any unique prefix, so `a` works for `added` and `s` for `security`, and `cargo xtask changelog append --help` lists every category. Wrap the text in single quotes so the shell leaves the backticks alone.

## Publishing a Release

Every change reaches `main` through a pull request, so a release is prepared on its own branch and merged like any other change. A ruleset on `main` enforces this where GitHub allows it, but private repositories on a free plan can't use rulesets, so there it's a rule to follow rather than one GitHub checks. The tag is created on the merge commit once the pull request is merged, and the GitHub release stays a draft until then, so nothing permanent happens before the release has been reviewed. Publishing the release is manual until a release workflow is added.

Run the commands from the repository root.

1. Create a release branch from an up-to-date `main` branch:

    ```bash
    git switch main
    git pull --ff-only
    git switch -c release/vX.Y.Z
    ```

2. Update `version` in `[workspace.package]` in the root `Cargo.toml`, then refresh `Cargo.lock` so it records the new version:

    ```bash
    cargo check --workspace
    ```

3. Compile the fragments under `changes/` into a new version section in `CHANGELOG.md`:

    ```bash
    cargo xtask changelog compile
    ```

    The task uses the workspace version from `Cargo.toml`, dates the section with today's date, updates the comparison links at the bottom of the file, and deletes the processed fragment directories. Review the new section before continuing.

4. Run the release checks:

    ```bash
    cargo xtask check
    prek run --all-files
    cargo deny check
    ```

5. Commit the release, push the branch, and open a pull request:

    ```bash
    git add Cargo.toml Cargo.lock CHANGELOG.md changes
    git commit -m "Prepare release vX.Y.Z"
    git push -u origin release/vX.Y.Z
    gh pr create --base main --title "Prepare release vX.Y.Z" --body "Bumps the version to X.Y.Z and compiles the changelog fragments into CHANGELOG.md."
    ```

6. Copy the new `CHANGELOG.md` section, without its heading, into a temporary `release-notes.md` file. Then create a draft release with it:

    ```bash
    gh release create vX.Y.Z --draft --title "vX.Y.Z" --notes-file release-notes.md
    ```

    A draft release has no tag yet. Its tag is created when it is published in step 10. Delete `release-notes.md` once the draft exists. If the project distributes binaries, build them from the release branch with `cargo build --release --locked` and attach them to the draft with `gh release upload vX.Y.Z <files>`.

7. Review the pull request and the draft release together. Check for:

    - The expected version in `Cargo.toml`, and matching version changes for the workspace crates in `Cargo.lock` with no unrelated lockfile changes.
    - A new `CHANGELOG.md` section with correctly grouped and worded entries and updated comparison links.
    - Clear migration guidance for any breaking changes.
    - Only the released fragment directories removed from `changes/`.
    - Release notes on the draft that match the new changelog section.
    - Any binaries attached to the draft.
    - Passing CI.

8. Before merging, make sure the release branch still contains the current `main`. Otherwise, changes merged into `main` after step 1 would be released without changelog entries, and any attached binaries would no longer match the tagged commit. From the release branch, count the commits on `main` that the branch is missing:

    ```bash
    git fetch origin
    git rev-list --count HEAD..origin/main
    ```

    A result of `0` means the branch is current. Any other result means it is behind, so don't merge it, and follow [Restarting a Release](#restarting-a-release) instead.

9. Merge the pull request, update `main`, and look up the merge commit, which is the release commit:

    ```bash
    gh pr merge release/vX.Y.Z --merge --delete-branch
    git switch main
    git pull --ff-only
    gh pr view release/vX.Y.Z --json mergeCommit --jq .mergeCommit.oid
    ```

    Confirm that the release commit has the same files as the release branch the draft was prepared from. Its second parent is the last commit on the release branch, so an empty result means they match:

    ```bash
    git diff --stat <release-commit>^2 <release-commit>
    ```

10. Tag the release commit, push the tag, and publish the draft:

    ```bash
    git tag -a vX.Y.Z <release-commit> -m "Release vX.Y.Z"
    git push origin vX.Y.Z
    gh release edit vX.Y.Z --draft=false --latest
    ```

    Naming the commit keeps the tag on the release commit even if something else has been merged into `main` since. Pushing the annotated tag before publishing means GitHub uses it rather than creating a lightweight tag when the release is published.

## Restarting a Release

A release has to be prepared again if `main` moves ahead of the release branch before it is merged, or if the release should not go ahead. Don't use the pull request's "Update branch" button to catch up, since that brings in new fragments without compiling them into the changelog. Instead, close the pull request and delete the draft release and the branch:

```bash
gh pr close release/vX.Y.Z --delete-branch
gh release delete vX.Y.Z --yes
```

Nothing has been tagged or published at this point, so nothing is lost. Start again from step 1 of [Publishing a Release](#publishing-a-release) when the release is ready.

## Fixing a Published Release

Releases are immutable once published. GitHub locks the tag and any attached files and adds a signed release attestation that `gh release verify vX.Y.Z` checks. Fix any problem through normal development and publish a new patch version instead.

Until it is published, a draft release can be edited or deleted freely. If the release pull request needs changes, push them to the release branch, then rebuild any attached binaries and replace them on the draft before merging.
