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

## Exam practice and answers

1. **Does map execute immediately?**

   **Answer:** No, adapters are lazy until consumed.

2. **Does move imply FnOnce only?**

   **Answer:** No; the body determines callable traits.

3. **How do iter and into_iter differ for Vec&lt;T&gt;?**

   **Answer:** iter borrows elements; into_iter consumes the owned vector.
