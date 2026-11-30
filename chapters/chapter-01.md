# 1. Getting Started

**Study goal:** explain the underlying mechanisms, predict program behavior, and implement small solutions without relying on memorized syntax. Examples marked `rust` are standalone; `rust,ignore` indicates a fragment or external setup.

## 1.1 Installation

Rust is a compiled systems language. rustc compiles crates, Cargo manages builds and dependencies, and rustup manages compiler toolchains. Install from [rustup.rs](https://rustup.rs/); a native linker is also necessary (e.g. platform C/C++ tools). Stable Rust is recommended for coursework. An edition selects source-language compatibility rules, not a compiler version. Rust 2024 code can link to earlier-edition libraries. Check toolchain and target before diagnosing errors.

```bash
rustup update stable
rustc --version
cargo --version
rustup show
```

**Why this feature exists.** The compiler is deliberately a gatekeeper rather than just a translator. Rust aims to make certain categories of low-level defects impossible in safe source code while retaining native code performance. Its compiler, package manager, documentation generator, and formatter are treated as one toolchain. Rustup separates toolchain selection from your operating system's package versions, so a course, team, or CI server can build the same project with the intended compiler.

**When to use it.** Use stable for ordinary applications, libraries, coursework, and production. Pin a toolchain in `rust-toolchain.toml` when reproducibility matters; use nightly only for an identified unstable feature or tool. If linking fails, check the target and native linker before rewriting Rust code. Cross-compilation needs both a Rust target and, often, a compatible linker and native libraries.

**How Rust compares with earlier languages.** C and C++ traditionally rely on separately selected compilers, build systems, and package managers. Java standardizes a VM and compilation toolchain; Python usually executes through an interpreter. Rust combines a native compilation model with an unusually cohesive, first-party project workflow. This does not mean every Rust project is portable without effort: OS APIs, C dependencies, and target support can still limit portability.

## 1.2 Hello, World!

An executable begins at main. The exclamation mark in println! indicates a macro, expanded during compilation. Formatting placeholders are checked against the arguments. Semicolons terminate statements; braces group statements and expressions. Compile using rustc main.rs, then execute ./main (Unix) or .\main.exe (Windows). A compile-time error is distinct from a runtime failure.

```rust
fn main() {
    let course = "Systems programming";
    println!("Welcome to {course}");
}
```

**Why this feature exists.** A small executable is useful because it isolates the build pipeline from application complexity. `main` establishes an entry point with ordinary Rust semantics; the formatting macro lets the compiler understand a variable-length format argument list and catch many mismatches before execution. Literal format strings also avoid treating arbitrary user input as an executable format string.

**When to use it.** Use direct `rustc` commands for tiny experiments, lecture demonstrations, and inspecting compiler diagnostics in isolation. Switch to Cargo when code needs dependencies, tests, several source files, or reproducible builds. Use `println!` for diagnostics and simple CLI output; choose structured logging when applications need levels, timestamps, or machine-readable records.

**How Rust compares with earlier languages.** C's `printf` uses a variadic API and historically relies heavily on correct format specifiers and argument types. C++ streams use overloaded operators, while Python f-strings evaluate at runtime. Rust formatting macros participate in type checking and use traits such as `Display` and `Debug`. They are not a special runtime language separate from Rust; the macro produces Rust expressions.

## 1.3 Hello, Cargo!

Cargo.toml describes a package, edition, and dependencies. src/main.rs is the usual binary crate root; src/lib.rs is the library root. Cargo.lock records resolved dependency versions. cargo check type-checks without final executable generation; cargo run builds and executes; cargo build --release uses optimized settings. Outputs live in target/. Use cargo fmt to format and cargo clippy to lint. A package can contain multiple binaries but at most one library.

```bash
cargo new exam_lab --edition 2024
cd exam_lab
cargo check
cargo run
cargo build --release
```

**Why this feature exists.** Real programs are dependency graphs rather than isolated source files. Cargo encodes package identity, versions, features and build targets in a manifest, resolves dependency graphs, and invokes the compiler with the correct options. Keeping the manifest in version control separates declared requirements from the exact resolved dependency set. This enables repeatable builds and lets tools reason about the project without reading arbitrary build scripts first.

**When to use it.** Start normal projects with `cargo new`. Use `cargo check` during the edit loop, `cargo test` before changes are integrated, and release builds for performance measurements. Commit lockfiles according to the project's reproducibility policy; executable applications especially need exact dependency resolution. Do not assume `cargo check` proves that the linker, build artifacts or runtime behavior are correct.

**How Rust compares with earlier languages.** Cargo is closer to npm, Maven or Python packaging than to a traditional Makefile, but it also coordinates native compilation, tests and documentation. CMake and Make can represent very flexible custom build processes, whereas Cargo encourages conventions and shared tooling. Native libraries and custom build scripts remain possible, but introduce additional platform and security considerations.

## Exam practice and answers

1. **Is an edition a compiler version?**

   **Answer:** No; editions select compatibility rules.

2. **What does cargo check omit?**

   **Answer:** Final code generation and linking.

3. **Why use Cargo?**

   **Answer:** Dependency resolution, repeatable builds and standard tooling.
