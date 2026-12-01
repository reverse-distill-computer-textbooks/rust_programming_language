# Declarative (macro_rules!) & Procedural Macros

*Covers Ch. 19.5 (2018 / 2021) and Ch. 20.5 (3rd Ed. Official / 2024).*

## What It Is & Why It Exists

Why can `vec![1, 2, 3]` and `println!("{} {}", a, b)` accept **variable numbers and heterogeneous types of arguments**, whereas Rust functions (`fn foo(...)`) have fixed parameter arity and types?
Because **macros** execute **metaprogramming before type checking** — transforming AST/token streams at compile time into valid Rust code!

## Macro Families Compared (Exam Reference Table)

| Kind | Invocation Syntax | How It Works | Example |
| --- | --- | --- | --- |
| **Declarative (`macro_rules!`)** | `name!(...)`, `name![...]`, `name!{...}` | Pattern matches syntax fragments (`expr`, `ident`, `ty`, `tt`, `stmt`, `pat`) and expands templates | `vec!`, `println!`, `make_vec!` |
| **Custom `#[derive]` proc macro** | `#[derive(Debug, Serialize)]` | Inspects `struct`/`enum` `TokenStream` and appends new `impl` blocks | `#[derive(HelloMacro)]` |
| **Attribute-like proc macro** | `#[route(GET, "/")]` | Transforms any item (`fn`, `struct`, etc.) given attribute args + item tokens | Web routing attributes |
| **Function-like proc macro** | `sql!(SELECT * FROM users)` | Arbitrary `TokenStream -> TokenStream` transformation bypassing macro-by-example rules | Compile-time SQL/HTML DSLs |

### Key `macro_rules!` Rules for Exams
1. **Expansion Timing:** Macros run **early in compilation** cleanly before borrow checking and type checking, so macros must be *brought into scope before they are called* (unlike functions defined later in the file).
2. **Fragment Designators:**
   - `$x:expr` matches an expression (`1 + 2`, `"hi"`)
   - `$i:ident` matches an identifier (`foo`)
   - `$t:ty` matches a type (`Vec<i32>`)
   - `$tt:tt` matches any single token tree (most flexible)
3. **Repetition Syntax:** `$( $x:expr ),*` matches zero or more comma-separated expressions (`+` for one or more, `?` for zero or one). In the expansion template, `$( ... )*` repeats once per matched `$x` binding!
4. **Macro Hygiene (Important!):** Variables declared inside a `macro_rules!` body (like `let temp_vec = ...;` or `let x = $val;`) live in an **isolated syntax hygiene context** so they **never accidentally shadow or overwrite a caller's variable named `temp_vec` or `x`!** (Procedural macros must emit explicit spans if they want caller-hygienic or unhygienic identifiers.)
5. **Procedural Macro Crate Requirement:** Procedural macros **must** live in their own dedicated crate with `proc-macro = true` in `Cargo.toml` (taking/returning `proc_macro::TokenStream`) due to compiler plugin linking constraints.

## Worked Walkthrough (`declarative_procedural_macros.rs`)

In [the source module](#/declarative_procedural_macros?tab=source):
1. `make_vec![10, 20, 30,]` parses zero or more comma-separated `$x:expr` items plus optional trailing comma `$(,)?`, expanding into a scoped block `{ let mut temp_vec = Vec::new(); ... temp_vec }`.
2. `btree_map! { "ownership" => 4, ... }` expands key-value pairs cleanly into `.insert($k, $v);` calls.
3. `hygienic_double!(7)` declares `let x = $val; x + x` internally while caller's own `let x = 100;` remains completely untouched (`x == 100`) — proving macro hygiene!

## Common Exam Pitfalls

1. **Expecting C `#define` text substitution bugs in `macro_rules!`:** Unlike C macros (`#define SQ(x) x*x` failing on `SQ(1+2)` -> `1+2*1+2 = 5`), Rust `$x:expr` wraps expressions as atomic AST nodes (`hygienic_double!(1 + 2)` yields `6`, NEVER `5`), and local bindings inside `macro_rules!` don't clash with caller names!
2. **Missing outer `{ ... }` in multi-statement macro expansion:** If a `macro_rules!` arm emits two statements (`let mut v = Vec::new(); v.push(...); v`) without double braces `{{ ... }}`, calling `let a = my_macro!();` fails to parse as one expression!

## Exam Practice Questions

1. **Question:** Give *three* concrete differences between Rust `macro_rules!` macros and Rust functions (`fn`).
<details><summary>Show Answer &amp; Explanation</summary>

1. **Variable arity & heterogeneous types:** A macro (`println!`, `vec!`) can accept arbitrary numbers of arguments of differing types, whereas `fn` has fixed arity and typed signatures.
2. **Code generation capabilities:** Macros can generate trait implementations (`impl Trait for Type`), struct fields, or syntax that functions cannot emit at runtime.
3. **Compile-time expansion & ordering:** Macros expand AST tokens early before type/borrow checking and must be declared/imported *before* their call sites, whereas functions can appear anywhere in a module.

</details>

2. **Question:** What happens if a caller declares `let temp = 99;` and invokes `hygienic_let!(5)` whose `macro_rules!` body also writes `let temp = $val;`? What feature of Rust guarantees this behavior?
<details><summary>Show Answer &amp; Explanation</summary>

The caller's `temp` **remains `99`** (it is not overwritten or shadowed by the macro's internal `temp = 5`). This is guaranteed by Rust's **macro hygiene** (`macro_rules!` assigns distinct syntax hygiene contexts to macro-introduced identifiers).

</details>
