# Cargo, Crates, Profiles & Compilation Pipeline

*Covers Ch. 1 (Getting Started) and Ch. 14.1 (Release Profiles) across Rust 2018, 2021, and 2024 editions.*

## What It Is & Why It Exists

In C/C++, beginners struggle with header inclusion guards, manual linker flags (`-lm`, `-lpthread`), and mismatched system toolchains. Rust bundles three responsibilities cleanly:

1. **`rustc`** — the compiler driver that parses, type-checks, borrow-checks, lowers to MIR (Mid-level IR), optimizes via LLVM, and emits machine code. Unlike Python or Java, Rust is **Ahead-of-Time (AOT)** compiled: compiled binaries run with zero VM or Rust runtime installed.
2. **`cargo`** — Rust's build manager, dependency resolver, test runner, and doc builder.
3. **Manifest & Lockfile (`Cargo.toml` vs `Cargo.lock`)** — `Cargo.toml` declares human-authored semver ranges (`^1.2`), while `Cargo.lock` pins exact resolved versions for reproducible builds.

```diagram
Rust Source (.rs) ─▶ Lex/Parse AST ─▶ HIR (Name/Type Resolution)
                                            │
                                            ▼
Native Binary / Lib ◀─ LLVM Codegen ◀─ MIR (Borrow Checker & Optimizations)
```

## Core Concepts for Exams

### `Cargo.toml` vs `Cargo.lock` Rules
| File | Who Edits It | Committed to Git? |
| --- | --- | --- |
| `Cargo.toml` | Developer (declares package name, `edition`, dependencies) | Always |
| `Cargo.lock` | `cargo` automatically | **Yes** for binary apps (`src/main.rs`); traditionally **no** for libraries (`src/lib.rs`) |

### Debug (`dev`) vs Release Profiles
Exams frequently test why identical Rust code behaves differently under `cargo run` vs `cargo run --release`:

| Setting | `[profile.dev]` (`cargo build`) | `[profile.release]` (`cargo build --release`) |
| --- | --- | --- |
| Optimization (`opt-level`) | `0` (fast compile, unoptimized) | `3` (aggressive inlining, vectorization) |
| Debug symbols | Included (`debug = true`) | Stripped or omitted |
| Integer overflow (`a + b`) | **Panics** in debug mode (`overflow-checks = true`) | **Wraps modulo $2^N$** (two's complement, `overflow-checks = false`) |
| `debug_assert!(...)` | Checked at runtime | Compiled out completely |

Notice that integer overflow in release builds is **not** C/C++-style Undefined Behavior (UB) — Rust defines it as two's-complement wrap! Still, if your algorithm relies on wrapping, saturating, or checked math regardless of profile, use `.checked_add()`, `.wrapping_add()`, or `.saturating_add()`.

### `cargo check` vs `cargo build`
- `cargo check` runs lexing, parsing, type checking, and borrow checking **without** generating machine code (LLVM codegen). It is dramatically faster during editing loops.
- `--locked` fails the build if `Cargo.lock` would need to be modified, guaranteeing CI determinism.

## Code Walkthrough

In [the source module](#/cargo_and_tooling?tab=source):
- `DEV_PROFILE` and `RELEASE_PROFILE` record default Cargo flags.
- `current_build_diagnostics()` inspects `cfg!(debug_assertions)` and pointer width (`usize::BITS == 64`) at **compile time** (`cfg!` evaluates to a boolean literal before codegen).
- `arithmetic_modes(250, 10)` shows `u8` overflow explicitly: `checked_add` yields `None`, `wrapping_add` yields `4` (`260 mod 256`), and `saturating_add` clamps at `255`.

See [Variables, Shadowing & Control Flow](#/variables_types_control) next to trace stack variables and expressions inside compiled functions.

## Common Exam Pitfalls

1. **Expecting `u8 + u8` overflow to panic in release mode:** `250u8 + 10` panics under `cargo test` (dev profile) and silently evaluates to `4` under `cargo build --release`. Use `checked_add` for safe validation.
2. **Confusing `edition` with compiler version (`rustc`):** Changing `edition = "2024"` opts into new syntax/rules without dropping crates compiled on `edition = "2018"` or `"2021"` in the same binary.

## Exam Practice Questions

1. **Question:** A student adds `200u8 + 100u8` inside a function. Under `cargo run`, the program crashes with `attempt to add with overflow`. Under `cargo run --release`, it prints `44`. Explain why this happens without invoking undefined behavior, and name two standard-library methods that make the behavior profile-independent.
<details><summary>Show Answer &amp; Explanation</summary>

`cargo run` uses the `[profile.dev]` defaults (`overflow-checks = true`), which insert runtime overflow traps and panic. `cargo run --release` disables runtime overflow checks (`overflow-checks = false`) and guarantees two's-complement wraparound (`300 mod 256 = 44`), unlike signed overflow UB in C/C++. To make overflow behavior independent of build flags, use `.checked_add(100)` (returns `None`), `.wrapping_add(100)` (always `44`), or `.saturating_add(100)` (always `255`).

</details>

2. **Question:** True or false: Can a crate using `edition = "2024"` depend on a library crate compiled with `edition = "2018"`? Why?
<details><summary>Show Answer &amp; Explanation</summary>

**True.** Editions in Rust are *opt-in syntax and static semantics per crate*; all editions compile down to the same HIR/MIR ABI inside `rustc`, ensuring seamless cross-edition crate interoperability.

</details>
