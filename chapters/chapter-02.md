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

## 2.2 Generating a secret

Cargo can install a random-number dependency. Use cargo add rand@0.9 for this example. An inclusive range 1..=100 includes both endpoints. Randomness is useful for gameplay but not for deterministic acceptance tests: inject a known secret into the comparison logic.

```rust,ignore
use rand::Rng;
fn main() {
    let secret = rand::rng().random_range(1..=100);
    assert!((1..=100).contains(&secret));
}
```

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

## Exam practice and answers

1. **Why use &mut String?**

   **Answer:** read_line appends to the buffer.

2. **What happens on 'dog'?**

   **Answer:** parse returns Err; the loop continues.

3. **How test a random game?**

   **Answer:** Supply a fixed secret and test less/equal/greater independently.
