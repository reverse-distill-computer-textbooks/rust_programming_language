# Variables, Shadowing, Primitive Types & Control Flow

*Covers Ch. 2–3 across Rust 2018, 2021, and 2024 editions.*

## What It Is & Why It Exists

Rust treats **immutability by default** as a clarity contract: variables bind once unless marked `mut`. Unlike Python or JS, variables cannot implicitly change types in place — yet **shadowing** (`let x = ...; let x = ...;`) lets a programmer transform a value cleanly (e.g., `"42"` -> `42: i32`) without inventing `x_str`, `x_int` names or leaving the binding mutable afterward.

## Formal Rules & Memory Model

### 1. Immutability vs `mut` vs Shadowing
Compare all three carefully on an exam:

| Mechanism | Syntax | Reassignable later? | Can change type? | Stack frame effect |
| --- | --- | --- | --- | --- |
| Immutable binding | `let x = 5;` | No | No (compile error) | Allocates `x: i32` |
| Mutable variable | `let mut x = 5;` | Yes (`x = 6;`) | **No** (`x = "hi"` is a type error!) | Mutates same memory slot in place |
| Shadowing | `let x = "5"; let x = x.len();` | Only if new `let` also has `mut` | **Yes** | Allocates a **new** binding that hides the old name in scope |

**`const` vs `let`:** Constants (`const MAX: u32 = 60 * 60;`) are evaluated at **compile time**, require an explicit type annotation, can live at global scope, and never allow `mut`.

### 2. Scalar & Compound Types (Stack Layout)
- **Integers:** `i8..i128`, `u8..u128`, plus pointer-sized `isize`/`usize` (array/slice indices are *always* `usize`).
- **`char` is 4 bytes (`32` bits):** A `char` stores a Unicode Scalar Value (`'🦀'`), **not** a 1-byte ASCII `char` like C!
- **Tuples `(T1, T2)`:** Fixed-length, heterogeneous (`let p: (i32, f64, bool) = ...`), accessed via `p.0` or destructured via `let (a, b, c) = p;`. Unit `()` is the zero-byte empty tuple returned by expressions with no meaningful value.
- **Arrays `[T; N]`:** Fixed length known at compile time, stored **inline on the stack** (`[0; 5]` initializes 5 zeros). Indexing past `N` panics at runtime (`index out of bounds`) rather than silently reading garbage memory like C.

### 3. Statements vs Expressions (Crucial Rust Rule!)
- **Statements** perform an action and return **nothing** (`let x = 6;` is a statement — `let y = (let x = 6);` is a **compile error**, unlike C's `y = (x = 6)`!).
- **Expressions** evaluate to a value: `5 + 6`, `{ let a = 1; a + 2 }`, `if cond { 1 } else { 2 }`, `match`, and `loop { break 42; }`.
- Adding a semicolon `;` at the end of a block turns the final expression into a statement evaluating to `()` — the #1 beginner compiler error in Rust functions with a return type!

### 4. Control Flow Nuances
- `if` conditions **must** be strict `bool` (no truthy integers like C's `if (1)`). Both `if` and `else` arms of an expression `if` must return compatible types.
- `loop` (infinite loop) can return a value via `break expr;`, whereas `while` cannot return a non-`()` value because the compiler cannot prove `while` ever runs `break expr;`.
- **Loop labels (`'outer: loop`)** disambiguate `break 'outer` or `continue 'outer` in nested loops.

## Worked Code Walkthrough

In [variables_types_control.rs](#/variables_types_control?tab=source):
1. `shadow_vs_mutate()` shadows `spaces: &str` (`"   "`) into `spaces: usize` (`3`) cleanly, then uses a block expression `{ let base = middle * 2; base + (spaces as i32) }` (note: **no semicolon** on `base + ...`!).
2. `collatz_steps_with_loop(6)` uses `loop { if n == 1 { break n; } ... }` as an expression returning `1`.
3. `find_first_pair_sum()` uses `'outer: for ...` and `break 'outer;` to exit both loops immediately on the first match.

See [Ownership, Stack vs Heap, Move & Copy](#/ownership_move_copy) next to understand how stack bindings manage heap memory.

## Common Exam Pitfalls ("Will It Compile?")

```rust
// TRAP 1: Trailing semicolon turns return expression into ()
fn plus_one(x: i32) -> i32 {
    x + 1; // ERROR: mismatched types, expected `i32`, found `()`
}

// TRAP 2: Mutating type without `let`
let mut s = "abc";
s = s.len(); // ERROR: expected `&str`, found `usize` (fix: `let s = s.len();`)

// TRAP 3: Mismatched types in `if` expression
let n = if true { 5 } else { "six" }; // ERROR: `if` and `else` have incompatible types
```

## Exam Practice Questions

1. **Question:** Does the following compile? If yes, what does it print? If no, why?
```rust
fn main() {
    let x = 5;
    let x = x + 1;
    {
        let x = x * 2;
        print!("{x},");
    }
    print!("{x}");
}
```
<details><summary>Show Answer &amp; Explanation</summary>

**Yes, it compiles and prints `12,6`.** The inner `{ let x = x * 2; }` creates a new shadow binding (`12`) scoped only to the inner block; when the inner block ends, the outer `let x = x + 1` (`6`) is visible again. Shadowing never mutates the outer binding in place.

</details>

2. **Question:** Why does `let a = [10, 20, 30]; let idx = 5; a[idx]` fail safely compared to C, and is that failure caught at compile time or runtime in general?
<details><summary>Show Answer &amp; Explanation</summary>

Rust inserts a runtime bounds check (`idx < a.len()`) before indexing, so an out-of-bounds access triggers a controlled **panic** instead of C's undefined memory read. When `idx` comes from runtime input (or a non-constant variable), the failure occurs at **runtime** (constant literals may also warn/deny at compile time via `unconditional_panic` lint).

</details>
