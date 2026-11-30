# 13. Functional Language Features: Iterators and Closures

**Study goal:** explain the mechanisms, trace examples, and predict errors. Blocks marked `rust` are standalone; `rust,ignore` requires setup or is a fragment.

## 13.1 Closures

Closures are anonymous callable values that may capture surrounding variables. The compiler infers parameter and return types from use. Captures may borrow, mutably borrow or move. FnOnce can consume captured values, FnMut can mutate captured state, and Fn supports calls through shared access. A move closure captures by value, but may still implement Fn if it only reads its captures. Use closure traits as bounds to express calling requirements.

```rust
fn main() {
    let offset = 10;
    let shift = |x: i32| x + offset;
    assert_eq!(shift(5), 15);
    let mut n = 0;
    let mut tick = || { n += 1; n };
    assert_eq!((tick(), tick()), (1, 2));
}
```

**Why this feature exists.** A closure packages behavior together with the surrounding values it uses. This lets callers provide custom operations without constructing a separate named type or manually passing a context pointer. Rust analyzes how each closure captures and uses its environment, and the `Fn`, `FnMut`, and `FnOnce` traits communicate whether the closure can be called through a shared reference, requires mutable access, or may consume captured values.

**When to use it.** Use closures for short behavior passed to an iterator, event handler, sorting key, retry function or worker task. Use a named function when the behavior is substantial or reused without captured state. Add `move` when the closure must own its captures, such as a thread that can outlive the current scope, but remember that moving a reference does not extend its referent's lifetime. Choose callable trait bounds that match the number of calls and access needed; an API that calls exactly once can accept more closures with `FnOnce`.

**How Rust compares with earlier languages.** C function pointers do not carry captured state unless a context is passed separately. C++ lambdas have explicit capture choices and similar efficient compilation; Java lambdas capture effectively final local variables, and Python closures use dynamically managed objects. Rust's closures combine efficient concrete types with capture inference and borrow checking. The callable traits make resource consumption and repeatability part of the interface rather than an informal convention.

## 13.2 Processing a Series of Items with Iterators

Iterator::next returns Option&lt;Self::Item&gt;. Iterator adapters such as map and filter are lazy; consumers such as collect, sum and for_each drive them. iter yields shared references, iter_mut mutable references, and into_iter typically consumes owned collections. collect needs a target type, inferred or explicit. filter sees a reference to each item; map receives the item itself. An iterator is a stateful traversal, not necessarily a collection.

```rust
fn main() {
    let v = vec![1, 2, 3, 4];
    let even_squares: Vec<_> = v.iter().copied()
        .filter(|n| n % 2 == 0).map(|n| n * n).collect();
    assert_eq!(even_squares, vec![4, 16]);
    assert_eq!(v.len(), 4);
}
```

**Why this feature exists.** An iterator is a stateful producer of elements, and the `Iterator` trait separates traversal from collection representation. Lazy adapters describe a transformation pipeline without necessarily storing intermediate results. Only a consumer such as `collect`, `sum`, `find`, or a loop drives the pipeline. This makes it possible to compose operations while retaining static item types and avoiding unnecessary allocations.

**When to use it.** Use iterators for transformations, filtering, aggregation and searches whose intent can be expressed as a sequence of steps. Use `iter`, `iter_mut`, or `into_iter` according to whether elements should be borrowed, mutated, or moved. Prefer `find` or `any` when only the first match or existence matters, and avoid collecting when a consumer can operate directly. Use explicit loops when complex early exits, state transitions or debugging clarity make the pipeline harder to read. Laziness does not guarantee termination: an infinite iterator requires an appropriate bound or short-circuiting consumer.

**How Rust compares with earlier languages.** Python generators and Java streams similarly support lazy pipelines, and C++ ranges provide strongly typed views. Rust integrates iterators with ownership and borrowing: each produced item has a type that says whether it is owned or a reference. Monomorphized adapters often optimize into ordinary loop-like machine code without requiring virtual dispatch or intermediate containers. This reflects a broader goal of high-level abstractions with low runtime overhead.

## 13.3 Improving Our I/O Project

Iterator-driven argument parsing can avoid collecting every argument. next extracts required values, and ok_or converts Option into Result. Iterator adapters implement search without manually pushing results. Returning an iterator can avoid allocating a vector, but its lifetime must account for captured inputs. Prefer a clear pipeline over clever nested combinators.

```rust
fn matching<'a>(text: &'a str, query: &'a str) -> impl Iterator<Item=&'a str> + 'a {
    text.lines().filter(move |line| line.contains(query))
}
fn main() {
    assert_eq!(matching("ab\nxy\nabc", "ab").count(), 2);
}
```

**Why this feature exists.** The original I/O project separates configuration and search; iterators can express both without manual indexing and repeated temporary allocation. Consuming the command-line iterator transfers owned strings into configuration, while matching lines can borrow the input text. This is an example of aligning the iterator's item type and ownership model with the real lifetime of the data.

**When to use it.** Use a consuming iterator when the parser needs owned arguments and no other component needs the original collection. Use `next` and `ok_or` for required fields, and separate parsing from the operation itself. Use `filter` to express a search predicate and collect only when the caller requires a concrete collection. For streamed or large text, process matches incrementally. Avoid sacrificing error messages or readability for a shorter chain of combinators.

**How Rust compares with earlier languages.** The same algorithm can be expressed as Python comprehensions, Java streams or C++ ranges. Rust additionally exposes resource transfer through iterator selection: consuming an iterator can eliminate redundant clones, and returning borrowed lines can avoid allocations while preserving lifetime guarantees. The benefit depends on the chosen API and optimizer, not on the word iterator alone.

## 13.4 Performance in Loops vs. Iterators

Rust iterators are designed as zero-cost abstractions: static dispatch and inlining can eliminate adapter overhead. A loop and an iterator can compile to equivalent machine code. This is not a universal promise; allocation, bounds checks, vectorization, and closure capture matter. Benchmark optimized code with representative inputs. Do not compare debug build timing and conclude iterators are intrinsically slow.

```rust
fn main() {
    let xs = [1_i64, 2, 3, 4];
    let mut a = 0;
    for x in xs { a += x * x; }
    let b: i64 = xs.iter().map(|x| x * x).sum();
    assert_eq!(a, b);
}
```

**Why this feature exists.** A zero-cost abstraction means that using an abstraction should not inherently impose overhead compared with an equivalent implementation; it does not promise every program is fastest. Rust's concrete iterator types, inlining, monomorphization and optimizer often remove adapter layers and bounds checks that can be proven redundant. A manually written loop may have the same optimized form, or either version may be faster depending on memory access patterns and transformations.

**When to use it.** Select the version that best communicates the algorithm first, then benchmark optimized builds using representative data. Avoid comparing a debug build to an optimized build or measuring printing and allocation rather than the algorithm. Check whether unnecessary `collect` calls, clones or boxing dominate cost. When writing low-level code, inspect generated assembly or profiling results if a hot path is important. Prefer a readable loop when the abstraction obscures a state machine, not because iterators are categorically slower.

**How Rust compares with earlier languages.** C commonly expresses low-level loops directly and relies on compiler optimization. C++ templates and ranges share Rust's aspiration for zero-overhead abstraction. Java and Python can have runtime dispatch or interpreter overhead depending on implementation, although JITs and optimized libraries complicate comparisons. Rust's model makes static composition cheap in many cases without sacrificing ordinary memory-safety checks, but performance claims still require measurement.

## Exam practice and answers

1. **Does map execute immediately?**

   **Answer:** No, adapters are lazy until consumed.

2. **Does move imply FnOnce only?**

   **Answer:** No; the body determines callable traits.

3. **How do iter and into_iter differ for Vec&lt;T&gt;?**

   **Answer:** iter borrows elements; into_iter consumes the owned vector.
