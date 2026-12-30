# Template | Rust CLI

CarrNexa's template repository for Rust CLI projects.

## Required Software

The following software is required to use this repository:

| Name | Tested Versions | Notes |
| - | :-: | - |
| [Rust (rustup)](https://rustup.rs) | 1.101.0 | rustup installs the pinned toolchain from [rust-toolchain.toml](rust-toolchain.toml) automatically |
| [Git](https://git-scm.com/install/) | 2.55.0 | Only needed if cloning or contributing |
| [Git LFS](https://git-lfs.com) | 3.7.1 | Only needed if cloning or contributing |
| [GitHub CLI](https://cli.github.com) | 2.106.1 | Only needed for publishing releases |
| [uv](https://docs.astral.sh/uv/getting-started/installation/) | 0.11.24 | Only needed if contributing (installs pre-commit) |

> [!NOTE]
> The software versions listed above are known to work with this repository. Other versions may work as well, but it's not guaranteed.

## Using This Template

Generate a new project from this template with one of the following methods:

- **GitHub Web**: Go to [carrnexa/template-rust-cli](https://github.com/carrnexa/template-rust-cli) on GitHub and click the "Use this template" button in the top right corner.
- **GitHub CLI**: Utilize the GitHub CLI template feature by running:

    ```bash
    gh repo create <new-repo-name> --template carrnexa/template-rust-cli --clone
    ```

- **Git Clone**: Create an empty GitHub repository first, then clone the template repository and push it up to your remote.

    ```bash
    git clone git@github.com:carrnexa/template-rust-cli.git <new-repo-name>
    cd <new-repo-name>
    git remote set-url origin git@github.com:carrnexa/<new-repo-name>.git
    git push -u origin main
    ```

Once generated, update all project-specific values to avoid conflicts with the original template repository. At minimum, this includes:

| File | Values |
| - | - |
| [Cargo.toml](Cargo.toml) | `repository`, `default-members`, the `app-name-core` entry in `[workspace.dependencies]`, and `version`, reset to the new project's starting version, such as `0.1.0` |
| [crates/app-name-core/Cargo.toml](crates/app-name-core/Cargo.toml) | `name` and `description` |
| [crates/app-name-core/src/lib.rs](crates/app-name-core/src/lib.rs) | The crate doc comment, which describes the template rather than the project |
| [crates/app-name-cli/Cargo.toml](crates/app-name-cli/Cargo.toml) | `name`, `description`, the `[[bin]]` `name`, and the `app-name-core` dependency |
| [crates/app-name-cli/src/main.rs](crates/app-name-cli/src/main.rs) | The `name` in `#[command(...)]` and the `Cli` doc comment, which becomes the help description |
| [crates/app-name-cli/src/commands/example.rs](crates/app-name-cli/src/commands/example.rs) | The `app_name_core` import |
| [crates/app-name-cli/tests/cli.rs](crates/app-name-cli/tests/cli.rs) | `CARGO_BIN_EXE_app` and the expected help description |
| [.github/copilot-instructions.md](.github/copilot-instructions.md) | The crate names in the project context |
| [CHANGELOG.md](CHANGELOG.md) | Reset to an empty `[Unreleased]` section with no release sections or version links, as shown below |
| [changes/](changes/) | Every fragment directory deleted, with only `.gitkeep` kept |

> [!TIP]
> Name the crates after the project with a `-core` and `-cli` suffix, and rename their directories under `crates/` to match. For example, a project named `new-project` would use the crates `new-project-core` and `new-project-cli` in `crates/new-project-core/` and `crates/new-project-cli/`, import the core crate as `new_project_core`, and name the binary `new-project`.

The reset `CHANGELOG.md` keeps the header and points the `[Unreleased]` link at the new repository's commit history. The changelog task turns it into a comparison link when the first release is compiled.

```markdown
# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

[Unreleased]: https://github.com/carrnexa/<new-repo-name>/commits/main
```

After those updates are made, format the code and run the checks to confirm everything still builds and passes. Renaming the crates can change how imports sort, so the check fails until the code is formatted:

```bash
cargo xtask fmt
cargo xtask check
```

Then remove this section and update any remaining references below.

## Quickstart

Clone the repository:

```bash
git clone git@github.com:carrnexa/template-rust-cli.git
cd template-rust-cli
```

View available app commands and their usage:

```bash
cargo run -- -h
cargo run -- example -h
```

Build an optimized binary, which is written to `target/release/`:

```bash
cargo build --release
```

Install the binary to Cargo's bin directory so `app` can be run from anywhere:

```bash
cargo install --path crates/app-name-cli
```

## Repository Layout

| Path | Purpose |
| - | - |
| [crates/app-name-core/](crates/app-name-core/) | Library crate holding pure logic with no terminal, file, or process I/O |
| [crates/app-name-cli/](crates/app-name-cli/) | Binary crate that owns argument parsing, I/O, and exit codes |
| [xtask/](xtask/) | Repository automation run through `cargo xtask` |
| [changes/](changes/) | Changelog fragments for the next release |
| [docs/](docs/) | Process documentation |
| [hooks/](hooks/) | Git hook scripts run through pre-commit |

## Checks

Run these checks before opening a pull request. CI runs the same checks, with `cargo xtask check` on Linux and Windows and the others on Linux.

| Command | Runs |
| - | - |
| `cargo xtask check` | Format check, clippy, tests, and docs |
| `uvx pre-commit run --all-files` | Every pre-commit hook, including markdownlint, Prettier, and taplo |
| `cargo deny check` | The dependency license and advisory policy in [deny.toml](deny.toml) |

To run `cargo deny` locally, install it with `cargo install --locked cargo-deny`. The steps in `cargo xtask check` can also be run one at a time:

| Command | Runs |
| - | - |
| `cargo xtask fmt` | Formats all code in place |
| `cargo xtask lint` | Clippy with warnings treated as errors |
| `cargo xtask test` | All tests, including doc tests |
| `cargo xtask doc` | Docs with warnings treated as errors |

## VS Code

This repository includes workspace settings and recommended extensions for VS Code. When you first open the folder, trust the workspace and install the recommended extensions when prompted, or run **Extensions: Show Recommended Extensions** from the Command Palette. The formatters set in [.vscode/settings.json](.vscode/settings.json) do nothing until their extensions are installed.

## Git Hooks

This repository uses Git hooks to run a series of checks before code is committed and to prefix commit messages with the issue reference from the branch name. The prefix is added for the branch names GitHub and Jira create from an issue: `123-issue-title` becomes `GH-123:`, and `ABC-123-summary` or `feature/ABC-123-summary` becomes `ABC-123:`. Binary and data files are stored with Git LFS (see [.gitattributes](.gitattributes)), and files over 500 KB that are not tracked by LFS are rejected at commit time. If you are contributing to this project, set up Git LFS and install pre-commit, then add uv's tool folder to your `PATH`:

```bash
git lfs install
uv tool install pre-commit
uv tool update-shell
```

Open a new terminal so `pre-commit` is on your `PATH`, then install the hooks:

```bash
pre-commit install
```

The hooks record the Python that `pre-commit` runs from, so install them with the `pre-commit` that `uv tool install` added rather than through `uvx`, which runs from uv's cache and stops working when the cache is cleaned. The first commit takes a minute or two while pre-commit downloads Node.js and the hook tools. Later commits reuse them.

## References

The following documents provide additional information that may be useful when working on this project:

- [Release Process](docs/release-process.md): Versioning, changelog fragments, and publishing a release

## License

This project is licensed under the MIT License. See the [LICENSE](LICENSE) file for more details.
