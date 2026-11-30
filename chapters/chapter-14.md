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

**Why this feature exists.** Build profiles acknowledge that development and deployment optimize for different constraints. Frequent editing benefits from fast compilation and useful diagnostics; production builds may trade compilation time for better machine code. Cargo makes profile choices project-level configuration rather than expecting every developer to remember a long command line. Some settings, including overflow checks and panic behavior, affect observable failure semantics as well as performance.

**When to use it.** Use the default dev profile for rapid iteration and the release profile for deployment, realistic benchmarking and throughput measurements. Customize optimization level, debug information, link-time optimization or panic strategy only for a specific reason. For embedded targets, consider code-size optimization and target constraints. Keep correctness independent of overflow-check defaults by using explicit checked, saturating or wrapping operations. Verify that both debug and release builds satisfy requirements.

**How Rust compares with earlier languages.** C and C++ build systems traditionally define compiler flags in Makefiles, CMake configurations or IDE build variants. Java and Python use different compilation/runtime models and optimization choices. Cargo standardizes common native build profiles and integrates them with dependency builds. This reduces accidental inconsistency while retaining compiler-level control when systems developers actually need it.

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

**Why this feature exists.** A published crate is a reusable contract with other developers. Versioning and package metadata communicate compatibility, documentation, licensing and the intended public API. Cargo and crates.io make it possible to resolve and distribute dependency graphs reproducibly, but publication is also a commitment: other projects may rely on APIs that were originally internal conveniences.

**When to use it.** Publish a crate when it is independently useful and has a coherent public interface, tests, documentation and suitable licensing. Run `cargo package` and `cargo publish --dry-run` to inspect exactly what will be distributed. Keep credentials and private fixtures out of the package. Follow semantic-versioning conventions, document breaking changes, and use a yank when a published version should no longer be selected for new resolutions. A yank does not generally erase already locked dependencies.

**How Rust compares with earlier languages.** Package registries such as Maven Central, PyPI and npm have comparable distribution models. C and C++ ecosystems historically relied more on system packages, source archives or separately chosen package managers, though modern tools now exist. Rust's registry is integrated with its native build system and trait-based library ecosystem. This convenience does not eliminate supply-chain risk: dependency choice, version review, licensing and secure maintenance remain important.

## 14.3 Cargo Workspaces

A workspace groups related packages under one Cargo.lock and target directory by default. It enables consistent dependency versions, shared configuration and commands across members. A virtual manifest has [workspace] without [package]. A member still has its own manifest and compilation units. Select a package with -p or all members with --workspace.

```toml
[workspace]
members = ["corelib", "cli"]
resolver = "3"
```

**Why this feature exists.** A workspace coordinates several packages without erasing their separate compilation and API boundaries. Shared dependency resolution and a common target directory make related crates easier to build together. Workspace-level configuration reduces duplication while still allowing each member to express its own role and metadata. This is particularly useful for systems that contain a library, CLI, protocol types, and tooling.

**When to use it.** Use a workspace for a cohesive multi-package repository, such as a compiler with separate parsing and code-generation crates, or an application with a reusable core and several binaries. Keep a single package with modules when independent compilation or publication is unnecessary. Use workspace dependencies and package-specific commands to reduce duplicated configuration. Evaluate crate boundaries according to dependency direction, build time, testing and API stability rather than folder count.

**How Rust compares with earlier languages.** Multi-module Maven projects, Python monorepos and CMake superprojects provide related organizational mechanisms. Cargo's workspace is specifically built around multiple Rust packages sharing tooling and resolution while preserving crate-level compilation, ownership-aware APIs and visibility. It offers a standardized middle ground between a single monolithic crate and entirely independent repositories.

## 14.4 Installing Binaries with cargo install

cargo install builds and installs executable targets into Cargo's bin directory, typically ~/.cargo/bin. It is not a library dependency command; cargo add records dependencies. Use --version to constrain versions and --locked to use a packaged lockfile if available. Ensure Cargo's bin directory is on PATH.

```bash
cargo install --list
# Example: cargo install ripgrep --locked
```

**Why this feature exists.** Installing a binary crate solves a different problem from depending on a library. The user wants an executable available on their system, not source linked into their own application. Cargo can obtain a published package or another source and build a binary for the selected environment. This is convenient for developer tools that are written in Rust but used independently of the language.

**When to use it.** Use `cargo install` for command-line programs distributed as Rust binary crates. Use `cargo add` or a manifest dependency for libraries imported by a project. Specify versions and, where supported, `--locked` when reproducibility is important. Consider prebuilt binaries or the operating-system package manager when building from source is slow or platform tooling is unavailable. Review software provenance before installing executables.

**How Rust compares with earlier languages.** Python's `pipx`, npm's global CLI installation and operating-system package managers address similar goals. Rust's tool can compile native binaries from crate source using the same ecosystem used for library builds. This keeps distribution convenient but may require a compiler, linker and native dependencies; it does not mean installing software is equivalent to adding a trusted library dependency.

## 14.5 Extending Cargo with Custom Commands

An executable named cargo-foo on PATH can normally be invoked as cargo foo. This provides an extension mechanism without altering Cargo itself. Subcommands handle tasks such as coverage, security auditing or dependency maintenance. Review external tooling and pin versions for reproducible CI.

```bash
cargo --list
# An installed cargo-foo executable may expose cargo foo.
```

**Why this feature exists.** Cargo's subcommand convention lets the tooling ecosystem add capabilities without requiring every feature to be built into Cargo itself. External executables named with the appropriate prefix can participate in the normal command-line workflow. This keeps the package manager focused while allowing specialized tools to handle tasks such as coverage, dependency audits, size analysis and code generation.

**When to use it.** Use a Cargo subcommand when it solves an established workflow need and its behavior is documented. Prefer a tool that can be version-pinned in CI, and check whether the required capability already exists in standard Cargo. For a team-specific repeated task, consider an ordinary script before creating a generalized extension. Treat externally installed subcommands as executable code with the permissions of the invoking user.

**How Rust compares with earlier languages.** Git uses a similar external subcommand convention, while npm, Maven and other build systems have their own extension mechanisms. Rust benefits from a composable command-line ecosystem that is consistent with its normal native build workflow. The extension convention is a tooling design choice rather than a language feature, but it contributes to the practical experience of writing, testing and maintaining Rust software.

## Exam practice and answers

1. **Where do workspace profiles belong?**

   **Answer:** The workspace root manifest.

2. **Does cargo install add a library dependency?**

   **Answer:** No; cargo add is used for dependencies.

3. **Can a published version be overwritten?**

   **Answer:** No. Publish a new version or yank the old one when appropriate.
