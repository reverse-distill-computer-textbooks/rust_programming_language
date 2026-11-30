# 2. Programming a Guessing Game

**Study goal:** explain the underlying mechanisms, predict program behavior, and implement small solutions without relying on memorized syntax. Examples marked `rust` are standalone; `rust,ignore` indicates a fragment or external setup.

## 2.1 Input and parsing

An interactive program can be modeled as a state machine: read input, parse, compare, repeat or finish. stdin().read_line appends to &mut String and returns Result&lt;usize&gt; (bytes read). EOF is Ok(0). trim strips whitespace and parse::&lt;u32&gt; validates a numeric guess. Shadowing may change a binding's type; mutation cannot. Use a fresh buffer each iteration and handle bad input deliberately.

```rust,ignore
use std::io;
fn main() {
    let secret = 42_u32;
    loop {
        let mut input = String::new();
        if io::stdin().read_line(&mut input).unwrap() == 0 { break; }
        let Ok(guess) = input.trim().parse::<u32>() else {
            println!("Enter a nonnegative integer"); continue;
        };
        match guess.cmp(&secret) {
            std::cmp::Ordering::Less => println!("Higher"),
            std::cmp::Ordering::Greater => println!("Lower"),
            std::cmp::Ordering::Equal => { println!("Correct"); break; }
        }
    }
}
```

**Why this feature exists.** Interactive programs face external input that is not guaranteed to match the expected type. Rather than letting a parse failure silently produce a default integer, Rust represents that possibility in `Result`. The mutable text buffer makes the allocation and mutation explicit, while the parsed number is a separate typed value. This separates the textual representation from its meaning.

**When to use it.** Use this structure for REPLs, command-line utilities, protocol parsers and simple event loops. Treat EOF, invalid syntax, out-of-range values and I/O failure as separate cases. Reuse a buffer with `clear()` when allocating a new one per iteration matters, but avoid retaining slices across mutation. In a production loop, replace the illustrative `unwrap()` on I/O with propagation or a useful diagnostic.

**How Rust compares with earlier languages.** C programs often parse into an output parameter and inspect a status code; forgetting the status can cause invalid assumptions. Python commonly raises `ValueError`; Java uses exceptions for many parse failures. Rust's `Result` makes the potential failure visible at the type level without requiring a hidden exception path. Explicit matching is especially useful when the normal behavior after a bad guess is to continue.

## 2.2 Generating a secret

Cargo can install a random-number dependency. Use cargo add rand@0.9 for this example. An inclusive range 1..=100 includes both endpoints. Randomness is useful for gameplay but not for deterministic acceptance tests: inject a known secret into the comparison logic.

```rust,ignore
use rand::Rng;
fn main() {
    let secret = rand::rng().random_range(1..=100);
    assert!((1..=100).contains(&secret));
}
```

**Why this feature exists.** Randomness is separated from the standard input and comparison logic because it is an independent source of effects. The dependency ecosystem provides general-purpose generators and, when appropriate, cryptographically suitable randomness without requiring each application to implement a generator from scratch. A bounded sampling API describes the desired domain rather than forcing callers to manually transform raw random bits.

**When to use it.** Use a normal random-number generator for games, simulation and randomized tests. For reproducibility, inject a seeded generator or predetermined value. For tokens, passwords and security-sensitive identifiers, select an API whose cryptographic guarantees fit the application; a game example is not a security design. Avoid taking a random integer modulo an arbitrary range when unbiased sampling is important.

**How Rust compares with earlier languages.** C often exposes a global `rand()` state with limited guarantees; C++ has a richer random engine/distribution model, and Python has separate general and security-oriented random modules. Rust follows a trait-based ecosystem approach: the application can depend on a generator abstraction and choose an implementation. Cargo's versioned dependencies make the selected API explicit.

## 2.3 Comparing, looping and error handling

cmp returns Ordering with three variants. match handles every variant. break exits the nearest loop; continue skips to the next iteration. Expected parse errors should be handled rather than treated as programmer bugs. Separate pure game logic from I/O for testability.

```rust
fn hint(guess: u32, secret: u32) -> &'static str {
    match guess.cmp(&secret) {
        std::cmp::Ordering::Less => "higher",
        std::cmp::Ordering::Equal => "correct",
        std::cmp::Ordering::Greater => "lower",
    }
}
fn main() { assert_eq!(hint(5, 8), "higher"); }
```

**Why this feature exists.** The comparison operation has three mutually exclusive outcomes. Representing them as an enum prevents ambiguous conventions such as -1, 0 and 1, and makes the compiler enforce coverage in a `match`. Separating comparison from I/O also lets you test the decision rule without launching an interactive process. This is an early example of making a domain model reflect valid states.

**When to use it.** Use `cmp` and `match` when all ordering outcomes have different behavior. Use ordinary comparisons when only one condition matters, and pattern-based early exits for a single relevant case. Write pure functions for rules that should remain the same whether the caller is a terminal, GUI or network interface. Test boundary guesses and EOF as distinct cases.

**How Rust compares with earlier languages.** C's `strcmp` returns an integer whose sign must be interpreted; Java often uses a similar comparison convention. Rust's `Ordering` is a named sum type. Languages with algebraic data types, including ML and Haskell, already use this design. Rust brings it into systems programming, where compile-time coverage and explicit ownership can be combined with efficient execution.

## Exam practice and answers

1. **Why use &mut String?**

   **Answer:** read_line appends to the buffer.

2. **What happens on 'dog'?**

   **Answer:** parse returns Err; the loop continues.

3. **How test a random game?**

   **Answer:** Supply a fixed secret and test less/equal/greater independently.
