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

## Exam practice and answers

1. **Why is search's output lifetime tied to text, not query?**

   **Answer:** It returns slices of text; the query is only compared.

2. **Why separate stdout and stderr?**

   **Answer:** Pipelines should receive result data, not diagnostics.

3. **Why prefer BufReader for large files?**

   **Answer:** Bounded memory use and incremental processing.
