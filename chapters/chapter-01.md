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

## 1.2 Hello, World!

An executable begins at main. The exclamation mark in println! indicates a macro, expanded during compilation. Formatting placeholders are checked against the arguments. Semicolons terminate statements; braces group statements and expressions. Compile using rustc main.rs, then execute ./main (Unix) or .\main.exe (Windows). A compile-time error is distinct from a runtime failure.

```rust
fn main() {
    let course = "Systems programming";
    println!("Welcome to {course}");
}
```

## 1.3 Hello, Cargo!

Cargo.toml describes a package, edition, and dependencies. src/main.rs is the usual binary crate root; src/lib.rs is the library root. Cargo.lock records resolved dependency versions. cargo check type-checks without final executable generation; cargo run builds and executes; cargo build --release uses optimized settings. Outputs live in target/. Use cargo fmt to format and cargo clippy to lint. A package can contain multiple binaries but at most one library.

```bash
cargo new exam_lab --edition 2024
cd exam_lab
cargo check
cargo run
cargo build --release
```

## Exam practice and answers

1. **Is an edition a compiler version?**

   **Answer:** No; editions select compatibility rules.

2. **What does cargo check omit?**

   **Answer:** Final code generation and linking.

3. **Why use Cargo?**

   **Answer:** Dependency resolution, repeatable builds and standard tooling.
