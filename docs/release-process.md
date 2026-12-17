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
| `breaking.md` | Breaking Changes | Incompatible API, CLI flag, or configuration changes |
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

Follow these steps to publish a release. Step 6 is manual until a tag-triggered release workflow is added.

1. Start from an up-to-date `main` branch:

    ```bash
    git switch main
    git pull --ff-only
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
    cargo deny check
    ```

5. Commit the release, tag it, and push both:

    ```bash
    git add Cargo.toml Cargo.lock CHANGELOG.md changes
    git commit -m "Prepare release vX.Y.Z"
    git tag -a vX.Y.Z -m "Release vX.Y.Z"
    git push origin main vX.Y.Z
    ```

6. Create a GitHub release from the tag, using the new `CHANGELOG.md` section as the release notes. If the project distributes binaries, build them from the tag with `cargo build --release` and attach them to the release.

## Protected Branches

If `main` requires pull requests, make steps 2 through 5 on a `release/vX.Y.Z` branch without creating the tag, and merge it through a pull request. Then tag the merge commit on `main`, push the tag, and continue with step 6.

## Fixing a Published Release

Once a release has been published, never move, recreate, or force-update its tag. Fix the problem through normal development and publish a new patch version instead.
