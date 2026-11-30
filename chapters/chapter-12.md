# 12. An I/O Project: Building a Command Line Program

**Study goal:** explain the mechanisms, trace examples, and predict errors. Blocks marked `rust` are standalone; `rust,ignore` requires setup or is a fragment.

## 12.1 Accepting Command Line Arguments

std::env::args yields Unicode strings, including the executable name. args_os supports non-Unicode arguments. Skip the first element, validate the required arguments, and report missing ones. Avoid indexing directly into an unchecked argument vector. Treat parsing as a separate boundary.

```rust
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("{} user arguments", args.len());
}
```

**Why this feature exists.** Command-line arguments are external input supplied at process startup, so their count and contents cannot be assumed correct. Iterators permit arguments to be consumed as needed, and owned values let a configuration survive after parsing finishes. `args_os` matters because operating-system paths are not necessarily valid Unicode; the higher-level `args` interface is convenient only when its text assumption is appropriate.

**When to use it.** Use `std::env::args` for tiny utilities or lecture projects with known textual arguments. Use `args_os` or `PathBuf` for filesystem tools that must accept arbitrary platform filenames. For a real CLI with flags, subcommands, help and completion, consider a mature parser such as `clap`. Validate the argument count and content before indexing or constructing a configuration. Isolate parsing in a function that accepts an iterator or slice so tests do not have to launch a child process.

**How Rust compares with earlier languages.** C receives `argc` and `argv` and programmers must manage pointer validity, lengths and parsing conventions. Java gives `main` a string array, while Python uses `sys.argv`. Rust provides typed iterator APIs and explicit ownership of argument values, including platform-native string representations. It encourages converting untrusted external arguments into a validated domain type before passing them to the rest of a native program.

## 12.2 Reading a File

fs::read_to_string returns Result&lt;String, io::Error&gt;, and fails if input is not valid UTF-8. fs::read instead reads bytes. A BufReader is preferable for large files when streaming lines; it avoids allocating the entire file. File paths, permission errors and encoding errors are normal failures.

```rust
fn main() -> std::io::Result<()> {
    let path = std::env::temp_dir().join(format!("rust-notes-{}.txt", std::process::id()));
    std::fs::write(&path, "alpha\nbeta")?;
    let text = std::fs::read_to_string(&path)?;
    std::fs::remove_file(path)?;
    assert_eq!(text.lines().count(), 2);
    Ok(())
}
```

**Why this feature exists.** File reading is fallible because a path may not exist, permissions may deny access, the storage device may fail, or bytes may not match the assumed encoding. A high-level function such as `read_to_string` combines opening, reading and UTF-8 validation while returning an explicit error. It owns the result and releases the underlying file resource automatically; streaming APIs expose more control when loading everything is inappropriate.

**When to use it.** Use `read_to_string` for reasonably sized UTF-8 configuration files, source code and text fixtures. Use `read` for binary data or when encoding is unknown. Use `BufRead`/`BufReader` for large inputs, line processing, or bounded-memory streaming. Avoid assuming every valid path is Unicode. Handle missing files and permission failures distinctly when callers benefit from the distinction. If an input may be untrusted, set meaningful size and resource limits.

**How Rust compares with earlier languages.** C typically requires opening and closing a file explicitly and coordinating buffer sizes. C++ streams and Java's try-with-resources provide resource management abstractions; Python's `with open(...)` scopes cleanup. Rust uses ownership and `Drop` for ordinary resource release without requiring a separate with-statement, and returns typed `Result` values for ordinary I/O failure. The distinction between valid UTF-8 strings and arbitrary bytes is enforced by its data types.

## 12.3 Refactoring to Improve Modularity and Error Handling

Separate configuration parsing, business logic and external effects. A configuration constructor can return Result; run can return a boxed error when different error types must be propagated. Keep main responsible for user-visible diagnostics and exit status. Ownership choices matter: an owned configuration can outlive the argument iterator; borrowed configuration avoids copying but carries lifetimes.

```rust
struct Config { needle: String, path: String }
impl Config {
    fn build(mut args: impl Iterator<Item=String>) -> Result<Self, &'static str> {
        let needle = args.next().ok_or("missing query")?;
        let path = args.next().ok_or("missing file")?;
        Ok(Self { needle, path })
    }
}
fn main() {
    let c = Config::build(["x".into(), "a.txt".into()].into_iter()).unwrap();
    assert_eq!((c.needle.as_str(), c.path.as_str()), ("x", "a.txt"));
}
```

**Why this feature exists.** As code grows, mixing environment interaction, parsing, error presentation and computation in one function makes behavior difficult to test or change independently. A configuration type captures the assumptions the application needs before execution. Separating a library-like core from the entry point allows internal functions to use typed error propagation, while the boundary selects diagnostics and process status.

**When to use it.** Refactor when several responsibilities become entangled or when tests must invoke process startup just to exercise a calculation. Prefer small functions with explicit inputs, one configuration object for coherent settings, and a separate execution function. Avoid excessive abstractions for trivial scripts; introduce a boundary because it provides a testable contract or protects a real invariant. Let low-level functions return errors instead of printing or exiting, and let the top-level application decide how to report them.

**How Rust compares with earlier languages.** Modular design is not unique to Rust: structured C programs, object-oriented Java, and functional Python all benefit from separating concerns. Rust's ownership types, module visibility, `Result`, and Cargo library/binary distinction reinforce the boundary. An API can express whether it consumes configuration, borrows it, or mutates it, and the same validated core can be exercised independently of terminal I/O.

## 12.4 Adding Functionality with Test Driven Development

Test-driven development alternates writing a failing specification, minimal implementation, and refactoring. A pure search function returns references into input text; only the input text determines the output lifetime, not the query. Test multiple lines, no match, and case sensitivity. The following asserts a matching line without allocating copies of it.

```rust
fn search<'a>(query: &str, text: &'a str) -> Vec<&'a str> {
    text.lines().filter(|line| line.contains(query)).collect()
}
fn main() {
    assert_eq!(search("cat", "cat\ndog\nbobcat"), vec!["cat", "bobcat"]);
    assert!(search("fox", "cat").is_empty());
}
```

**Why this feature exists.** Test-driven development establishes a specific behavior before implementing or refactoring it. A pure search function takes input and returns matching data, so tests can directly compare the result without depending on files, command-line arguments or environment variables. Returning borrowed lines rather than allocating a new string for each match keeps the algorithm efficient while exposing the lifetime relationship in its signature.

**When to use it.** Start with a failing test for a small observable behavior, implement enough to pass, and refactor while tests remain green. Add cases for no matches, repeated matches, empty search terms and non-ASCII text according to the intended semantics. Keep file reading separate from matching. Use borrowed results when their lifetime naturally fits the original text; collect owned strings only if the results must survive beyond it. If matching must handle large files, design an incremental interface instead of returning every line at once.

**How Rust compares with earlier languages.** TDD is language-independent and widely used in Java, C++ and Python. Rust adds a resource-related dimension to the design: a search function can return references into its input with static lifetime guarantees, rather than requiring copies or exposing untracked views. C++ `string_view` can also avoid allocations but requires callers to preserve backing storage. Rust combines explicit behavior tests with compiler-enforced reference validity.

## 12.5 Working with Environment Variables

std::env::var returns Result&lt;String, VarError&gt;; var_os handles platform strings. Define how environment values affect behavior and whether an empty value is meaningful. Pass resolved options into pure logic rather than consulting global environment during every search. Rust 2024 environment mutation functions are unsafe because other threads may access the environment; avoid modifying it in parallel tests.

```rust
fn main() {
    let ignore_case = std::env::var_os("IGNORE_CASE").is_some();
    let (needle, line) = ("cat", "Cat");
    let found = if ignore_case { line.to_lowercase().contains(&needle.to_lowercase()) }
                else { line.contains(needle) };
    assert_eq!(found, ignore_case);
}
```

**Why this feature exists.** Environment variables provide process-level configuration without requiring new command-line flags or editing source. The distinction between an absent variable, an empty value, and a non-Unicode value can affect behavior. Hidden environment dependencies can make programs and tests unpredictable; converting them into explicit configuration once makes the core independent of the process environment.

**When to use it.** Use environment variables for deployment-specific configuration, feature toggles or externally supplied settings. Define precedence when a value can come from flags, environment and configuration files. Interpret absence and empty values deliberately. Avoid mutating the process environment from parallel tests; inject configuration values into the function instead. Do not print sensitive environment contents in logs or expose them in test failures.

**How Rust compares with earlier languages.** C exposes functions such as `getenv`, Java exposes `System.getenv`, and Python uses `os.environ`. Rust's fallible `var` interface distinguishes Unicode conversion and missing values, while `var_os` accepts platform-native representations. The core design advantage is not that environment variables are new, but that they can be converted into typed, owned configuration and then passed through a testable API with explicit error handling.

## 12.6 Redirecting Errors to Standard Error

println! writes to stdout, which may be piped into other programs; eprintln! writes to stderr, intended for diagnostics. Return a nonzero exit status on failure. ExitCode allows normal scope cleanup; process::exit skips destructors. Shell redirection can separate result data from errors.

```rust,ignore
fn main() -> std::process::ExitCode {
    if std::env::args().len() < 2 {
        eprintln!("usage: search <query>");
        return std::process::ExitCode::FAILURE;
    }
    println!("ready");
    std::process::ExitCode::SUCCESS
}
```

**Why this feature exists.** Standard output and standard error serve different consumers. Output may be structured data destined for a pipe, redirected file, or parser, while diagnostics inform the person operating the program. A successful exit status tells a parent process that the requested operation completed, independently of the exact words printed. Keeping these channels separate makes small tools composable.

**When to use it.** Write normal command results to stdout, diagnostics to stderr, and return a nonzero status for failures. Avoid mixing progress messages into machine-readable stdout. In applications, consider `ExitCode` and normal return paths so resources can be dropped; calling `process::exit` terminates without ordinary stack destruction. Test failure behavior by capturing stdout, stderr and exit status separately. Libraries should generally return errors rather than deciding which stream to use.

**How Rust compares with earlier languages.** This design comes from Unix and is shared by C, Python, shell and Java command-line tools. Rust supplies separate printing macros, typed error propagation and process exit abstractions alongside deterministic resource management. A robust Rust CLI can maintain the traditional Unix composability while ensuring that ordinary parsing and I/O errors are represented in its API instead of being hidden in global status or uncontrolled termination.

## Exam practice and answers

1. **Why is search's output lifetime tied to text, not query?**

   **Answer:** It returns slices of text; the query is only compared.

2. **Why separate stdout and stderr?**

   **Answer:** Pipelines should receive result data, not diagnostics.

3. **Why prefer BufReader for large files?**

   **Answer:** Bounded memory use and incremental processing.
