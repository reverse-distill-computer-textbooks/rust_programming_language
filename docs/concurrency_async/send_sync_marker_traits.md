# Extensible Concurrency: Send and Sync Marker Traits

*Covers Ch. 16.4 (Extensible Concurrency with the `Send` and `Sync` Traits) across Rust 2018, 2021, and 2024 editions.*

## What It Is & Why It Exists

Why doesn't Rust bake concurrency rules directly into the compiler keywords for just `Arc` and `Mutex`? Because thread safety in Rust lives **in the type system via two zero-method marker traits** in `std::marker`: **`Send`** and **`Sync`**!

This lets third-party libraries (e.g., `tokio`, `rayon`, lock-free queues) build brand-new concurrent primitives that integrate seamlessly with `rustc`'s data-race checks.

## Formal Definitions (Exact Exam Formulations!)

1. **`Send` (Transfer Ownership Across Threads):**
   - A type `T` is `Send` if **ownership of a value of type `T` can be safely transferred (moved)** from one thread to another.
   - Almost all primitive and standard owned types (`i32`, `String`, `Vec<T>` when `T: Send`, `Box<T>`) are `Send`.
   - Notable `!Send` types: **`Rc<T>`** (non-atomic refcount), **`MutexGuard<'_, T>`** (on OSs where mutexes must unlock on the locking thread), and **raw pointers (`*const T`, `*mut T`)**.

2. **`Sync` (Share Immutable References Across Threads):**
   - **Canonical Definition (Memorize!):**
     $$\text{`T: Sync`} \iff \text{`\&T: Send`}$$
     That is, `T` is `Sync` if and only if an **immutable reference `&T`** can be safely sent to (read concurrently by) another thread!
   - Why isn't `RefCell<T>` `Sync`? Calling `borrow_mut()` only needs `&RefCell<T>` (immutable ref) and updates a non-atomic borrow counter! If two threads held `&RefCell<T>`, they could race on that counter and get simultaneous `&mut T` — so `RefCell<T>: !Sync`! Yet **`RefCell<T>` IS `Send`** (if `T: Send`) because moving exclusive *ownership* of a `RefCell` leaves zero references behind!
   - Why IS `Mutex<T>` `Sync` (for `T: Send`)? Because `Mutex::lock(&self)` synchronizes interior access cleanly with OS/atomic locking, turning `&Mutex<T>` safe across threads!

### Automatic Derivation & `unsafe impl` Rule
- `Send` and `Sync` are **auto traits**: a struct/enum composed **entirely** of `Send` fields is automatically `Send`, and composed entirely of `Sync` fields is automatically `Sync`!
- Manually implementing `Send` or `Sync` for custom types (e.g., wrapping raw pointers `*mut T`) **requires `unsafe impl Send`** because the compiler cannot verify your synchronization invariant automatically.

```diagram
  Type                  Send?     Sync?     Why?
  ─────────────────────────────────────────────────────────────────────────────
  i32 / String / Vec    YES       YES       Immutable &T safe; no unsync mut
  RefCell<T> / Cell<T>  YES*      NO        Move is safe; &RefCell mutates unsync
  Mutex<T>              YES*      YES*      Lock serializes interior mutation
  Rc<T>                 NO        NO        Non-atomic refcount races if cloned!
  Arc<T>                YES**     YES**     Atomic refcount (**requires T: Send+Sync)
  *const T / *mut T     NO        NO        Compiler opts out; needs unsafe impl
```

## Worked Walkthrough (`send_sync_marker_traits.rs`)

In [the source module](#/send_sync_marker_traits?tab=source):
1. `assert_send::<T: Send>()` and `assert_sync::<T: Sync>()` verify marker bounds purely at compile time with zero runtime work.
2. `ThreadSafePacket` contains `u64`, `String`, and `Arc<Mutex<bool>>` — therefore `rustc` auto-derives `ThreadSafePacket: Send + Sync`.
3. `RefCell<i32>` passes `assert_send::<RefCell<i32>>()`, demonstrating a real-world type that **is `Send` while being `!Sync`**!

## Common Exam Pitfalls ("Will It Compile?")

```rust
// TRAP 1: Sharing `&RefCell<T>` or `Arc<RefCell<T>>` across threads
let x = Arc::new(RefCell::new(0));
thread::spawn(move || *x.borrow_mut() += 1);
// ERROR[E0277]: `RefCell<i32>` cannot be shared between threads safely (`!Sync`)!
// Wait: Why did `Arc<RefCell<i32>>` fail? Because `Arc<T>: Send + Sync` ONLY when `T: Send + Sync`!

// TRAP 2: Assuming `Mutex<Rc<i32>>` makes `Rc` thread-safe
let m = Mutex::new(Rc::new(5));
// Putting `Rc` inside a `Mutex` still requires `T: Send` to move `Mutex<T>` across threads!
// Since `Rc<i32>: !Send`, `Mutex<Rc<i32>>` is ALSO `!Send` and `!Sync`!
```

## Exam Practice Questions

1. **Question:** Give the exact formal relationship between `Sync` and `Send`, and use it to explain why `Cell<i32>` is `Send` yet `!Sync`, whereas `Arc<T>` requires `T: Send + Sync` in order to be `Send`.
<details><summary>Show Answer &amp; Explanation</summary>

`T` implements `Sync` **if and only if `&T` implements `Send`** (meaning shared references to `T` can safely be passed across threads).
- `Cell<i32>` **is `Send`** because moving sole ownership of a `Cell` to another thread leaves zero aliases in the original thread; it is **`!Sync`** because `&Cell<i32>` permits non-atomic unsynchronized writes via `.set()`, which would race if two threads held `&Cell`.
- `Arc<T>` allows multiple threads to hold shared ownership (`Clone`) and drop `T` from *any* thread (`Send` needed for destruction) while reading `&T` concurrently (`Sync` needed for shared access), so `Arc<T>` is `Send + Sync` only when `T: Send + Sync`.

</details>

2. **Question:** Can you implement `Send` for a struct containing a raw pointer `*mut u8` cleanly in safe Rust (`impl Send for MyPtr {}`)? Why or why not?
<details><summary>Show Answer &amp; Explanation</summary>

**No.** `Send` and `Sync` are **`unsafe trait`s**, so manual implementation requires `unsafe impl Send for MyPtr {}`. Raw pointers have no compiler-checked aliasing or synchronization guarantees, so asserting thread safety is a promise upheld solely by programmer invariants that `rustc` cannot prove.

</details>
