# Lifetimes, Elision Rules, Struct Borrows & Variance

*Covers Ch. 10.3 (Validating References with Lifetimes) across Rust 2018, 2021, and 2024 editions.*

## What It Is & Why It Exists

Every reference `&T` has a **lifetime** — the scope during which that borrow is guaranteed to remain valid. Usually Rust infers lifetimes silently, **except** when a function takes multiple input references and returns a reference whose origin depends on runtime control flow:

```rust
fn longest(x: &str, y: &str) -> &str { ... } // AMBIGUOUS: does return live as long as `x` or `y`?
```

**Crucial Mindset Shift for Exams:** Lifetime annotations (`'a`) **never change how long any value actually lives!** They only describe the *relationship* between input and output reference lifetimes so the borrow checker can prove the returned reference cannot dangle.

```diagram
  outer `novel` (`s1`)  : |────────────────────────────────────────| 'long
  inner `s2`            :        |────────────────| 'short
  longest::<'a>(&s1,&s2):        |────────────────| 'a = min('long, 'short)
```

## Formal Rules for Exams

### 1. The Generic Constraint `'a`
In `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str`:
- `'a` gets instantiated to the **intersection (shorter overlap)** of the lifetimes of `x` and `y`.
- If `result = longest(&s1, &s2);`, then `result` CANNOT be used after the *shorter* of `s1` or `s2` drops — **even if at runtime `longest` returned `s1`!** Why? Because the borrow checker validates calls solely against the function *signature*, not its runtime branches.
- Contrast `always_first<'a>(x: &'a str, _y: &str) -> &'a str`: because `_y` does not share `'a`, the return value stays valid as long as `x` alone lives!

### 2. Lifetime Elision: The 3 Compiler Rules (Memorize Verbatim!)
`rustc` applies three deterministic rules to infer omitted lifetimes in function/method signatures; if any output lifetime remains ambiguous after Rule 3, compilation fails (`missing lifetime specifier`):

1. **Rule 1 (Inputs):** Each elided reference parameter gets its own distinct lifetime parameter (`fn foo(x: &str, y: &str)` -> `fn foo<'a, 'b>(x: &'a str, y: &'b str)`).
2. **Rule 2 (Single Input):** If there is **exactly one** input lifetime parameter, that lifetime is assigned to **all** elided output lifetimes (`fn first_word(s: &str) -> &str` -> `fn first_word<'a>(s: &'a str) -> &'a str`).
3. **Rule 3 (Method `&self` / `&mut self`):** If there are multiple input lifetimes AND one of them is `&self` or `&mut self`, **the lifetime of `self` is assigned to ALL elided output lifetimes!**

### 3. Structs Holding References (`struct Excerpt<'a>`)
Any struct storing a reference (`part: &'a str`) MUST declare `<'a>` on the struct definition — meaning **no instance of `Excerpt<'a>` may outlive the referent of `part`**.

### 4. `'static` Lifetime vs `T: 'static` Bound (Classic Exam Trap!)
- **`&'static str`** (type): A reference valid for the entire program duration (e.g., string literals baked into the binary `.rodata` segment).
- **`T: 'static`** (trait bound — e.g., on `std::thread::spawn`): Does **NOT** mean "only pass global constants"! It means **`T` owns its data or contains no non-`'static` temporary borrows**, so `String`, `Vec<i32>`, and `i32` ALL satisfy `T: 'static`!

## Worked Walkthrough (`lifetimes_and_borrow_scope.rs`)

In [the source module](#/lifetimes_and_borrow_scope?tab=source):
1. `always_first(&s1, &s2)` outlives the inner `{ let s2 = ...; }` block because `_y` is not tied to `'a`, whereas `longest(&s1, &s2)` ties both to the inner block's `'a`.
2. `ImportantExcerpt<'a>::announce_and_return_part(&self, announcement: &str) -> &str` compiles with *zero* explicit lifetime annotations on the method signature thanks to Rule 1 (`'a`, `'b`) + Rule 3 (`self` lifetime `'a` wins).
3. `requires_static_bound(runtime_owned)` passes a freshly heap-allocated `String` to a `T: 'static` parameter, proving owned runtime types satisfy `T: 'static`.

## Common Exam Pitfalls ("Will It Compile?")

```rust
// TRAP 1: Using `longest` result after the shorter argument drops
let s1 = String::from("long");
let res;
{
    let s2 = String::from("x");
    res = longest(&s1, &s2); // `res` gets intersection lifetime = `s2`'s block!
}
println!("{res}"); // ERROR[E0597]: `s2` does not live long enough (even though `s1` is longer!)

// TRAP 2: Returning reference to local temporary inside `'a` function
fn bad<'a>(x: &'a str) -> &'a str {
    let local = String::from("temp");
    &local // ERROR[E0515]: cannot return reference to local variable `local`
}
```

## Exam Practice Questions

1. **Question:** Apply the 3 lifetime elision rules step by step to determine whether each signature compiles without explicit annotations:
- (a) `fn trim_front(s: &str) -> &str`
- (b) `fn pick(a: &str, b: &str) -> &str`
- (c) `impl<'a> Holder<'a> { fn get(&self, tag: &str) -> &str }`
<details><summary>Show Answer &amp; Explanation</summary>

- **(a) Compiles:** Rule 1 assigns `s: &'a str`; Rule 2 sees 1 input lifetime and assigns `'a` to the output `&'a str`.
- **(b) Does NOT compile:** Rule 1 assigns `a: &'a str, b: &'b str`. Rule 2 doesn't apply (2 inputs), Rule 3 doesn't apply (no `&self`), so output lifetime is ambiguous!
- **(c) Compiles:** Rule 1 gives `&'s self` and `tag: &'b str`; Rule 3 assigns `self`'s lifetime to the output `&'s str`.

</details>

2. **Question:** A student writes `fn spawn_task<T: 'static>(val: T)` and asks why `spawn_task(String::from("dynamic"))` compiles even though the `String` is freed before the program exits. How do you explain this?
<details><summary>Show Answer &amp; Explanation</summary>

A `T: 'static` **trait bound** means "if `T` holds any references, they must be `'static`" — or equivalently, "`T` could legally be kept alive until `'static` if the callee chooses." An *owned* type like `String` contains zero short-lived borrows (`ptr` points to heap memory it owns exclusively), so moving ownership of a `String` into `spawn_task` guarantees it will never dangle regardless of how long the callee keeps it.

</details>
