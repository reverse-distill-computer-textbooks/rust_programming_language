# 14. More about Cargo and Crates.io

**Study goal:** explain the mechanisms, trace examples, and predict errors. Blocks marked `rust` are standalone; `rust,ignore` requires setup or is a fragment.

## 14.1 Customizing Builds with Release Profiles

Cargo profiles control optimization, debug information, overflow checks and panic strategy. dev favors compilation speed and debugging; release favors runtime performance. Profile settings belong in the workspace root manifest. Optimizations may change performance substantially but should not alter defined behavior except configured settings such as overflow checks. Use explicit arithmetic semantics if overflow matters.

```toml
[profile.release]
opt-level = 3
lto = true
overflow-checks = true
```

## 14.2 Publishing a Crate to Crates.io

Publishing makes a version available for others to depend on. Write useful documentation, choose a unique package name, include license metadata, verify included files with cargo package --list, and dry-run publication. Semantic versioning communicates compatibility; a breaking API normally requires a major version increment for stable 1.x+ packages. Published versions cannot be overwritten; yanking prevents most new resolutions without deleting existing lockfile use.

```toml
[package]
name = "example-course-library"
version = "0.1.0"
edition = "2024"
license = "MIT"
description = "Example manifest for coursework"
```

## 14.3 Cargo Workspaces

A workspace groups related packages under one Cargo.lock and target directory by default. It enables consistent dependency versions, shared configuration and commands across members. A virtual manifest has [workspace] without [package]. A member still has its own manifest and compilation units. Select a package with -p or all members with --workspace.

```toml
[workspace]
members = ["corelib", "cli"]
resolver = "3"
```

## 14.4 Installing Binaries with cargo install

cargo install builds and installs executable targets into Cargo's bin directory, typically ~/.cargo/bin. It is not a library dependency command; cargo add records dependencies. Use --version to constrain versions and --locked to use a packaged lockfile if available. Ensure Cargo's bin directory is on PATH.

```bash
cargo install --list
# Example: cargo install ripgrep --locked
```

## 14.5 Extending Cargo with Custom Commands

An executable named cargo-foo on PATH can normally be invoked as cargo foo. This provides an extension mechanism without altering Cargo itself. Subcommands handle tasks such as coverage, security auditing or dependency maintenance. Review external tooling and pin versions for reproducible CI.

```bash
cargo --list
# An installed cargo-foo executable may expose cargo foo.
```

## Exam practice and answers

1. **Where do workspace profiles belong?**

   **Answer:** The workspace root manifest.

2. **Does cargo install add a library dependency?**

   **Answer:** No; cargo add is used for dependencies.

3. **Can a published version be overwritten?**

   **Answer:** No. Publish a new version or yank the old one when appropriate.
