# Fearless Concurrency: Threads, mpsc Channels & Arc<Mutex<T>>

*Covers Ch. 16.1–16.3 across Rust 2018, 2021, and 2024 editions.*

## What It Is & Why It Exists

In C/C++, data races (two threads accessing the same memory unsynchronized, with at least one write) are **Undefined Behavior** and notoriously hard to reproduce. Rust achieves **Fearless Concurrency**: its ownership and type system catch data races **at compile time** before your program can even run!

Rust teaches two complementary concurrency models in Chapter 16:
1. **Message Passing (`std::sync::mpsc`):** *"Do not communicate by sharing memory; share memory by communicating."*
2. **Shared-State Synchronization (`Arc<Mutex<T>>` / `RwLock<T>`):** Lock-guarded shared access across threads.

## Formal Rules & Patterns for Exams

### 1. OS Threads (`thread::spawn`, `move`, and `JoinHandle`)
- `thread::spawn` starts a **1:1 OS thread** (`std::thread`). If the main thread exits before spawned threads finish, OS threads are killed abruptly unless you call `handle.join().unwrap()`!
- **Why `thread::spawn(move || ...)` usually requires `move`:** A spawned thread could outlive the spawning function's stack frame! Therefore `thread::spawn` requires the closure to satisfy **`'static`** (no short-lived local borrows allowed — ownership must move into the thread!).

### 2. Message Passing (`mpsc::channel`) — Ownership Transfer!
`mpsc` stands for **Multiple Producer, Single Consumer**:
- `let (tx, rx) = mpsc::channel();`: `tx` (transmitter) can be `.clone()`d for multiple producer threads; `rx` (receiver) has one consumer owner.
- **`tx.send(val)` TAKES OWNERSHIP of `val`!** After calling `tx.send(s)` in Thread A, Thread A **cannot** read or modify `s` anymore — preventing Thread A and Thread B from racing on `s` without needing locks!
- `rx.recv()` blocks until a message arrives (returns `Err` when **all** `tx` senders are dropped); `rx.try_recv()` is non-blocking; `for msg in rx` iterates until all `tx` senders drop.

```diagram
  Thread 1 ──(tx1.send(String))──┐  moves ownership!   ┌──▶ Main Thread (`rx`)
  Thread 2 ──(tx2.send(String))──┴─────────────────────┘
```

### 3. Shared-State Concurrency (`Arc<Mutex<T>>`)
- Why `Arc<T>` instead of `Rc<T>`? `Rc<T>` uses non-atomic reference count increments (`!Send + !Sync`). **`Arc<T>`** uses **atomic CPU instructions** (`Send + Sync` when `T: Send + Sync`).
- Why `Mutex<T>` inside `Arc`? `Arc<T>` itself only gives shared immutable `&T` access (just like `Rc<T>`). **`Mutex<T>` provides interior mutability across threads** — `.lock()` blocks until exclusive access is acquired and returns a RAII **`MutexGuard<'_, T>`** (implementing `DerefMut` + `Drop` to unlock automatically when leaving scope!).
- **Does Rust prevent deadlocks statically?** **NO!** Rust prevents *data races* statically at compile time, NOT logic deadlocks (e.g., Thread 1 locks `A` then waits on `B`, while Thread 2 locks `B` then waits on `A`) or race conditions in non-atomic ordering!

## Worked Walkthrough (`threads_channels_mutex.rs`)

In [the source module](#/threads_channels_mutex?tab=source):
1. `collect_from_two_producers()` creates `(tx1, rx)`, clones `tx2 = tx1.clone()`, moves each into separate threads, sends Strings (transferring ownership!), joins both threads (which drops `tx1` & `tx2`), so `rx.into_iter().collect()` terminates cleanly!
2. `parallel_increment(10, 5)` wraps `Mutex::new(0)` in `Arc`, clones 10 `Arc` handles into 10 spawned threads, locks via `c.lock().unwrap()`, adds `per_thread`, and automatically unlocks via `MutexGuard::drop` at the end of every thread closure.

See [Send & Sync Marker Traits](#/send_sync_marker_traits) next for the type-theoretic foundation behind `Arc` vs `Rc`, and [Async, Futures & Pin](#/async_futures_pin) for lightweight cooperative concurrency.

## Common Exam Pitfalls ("Will It Compile?" / Runtime Deadlocks)

```rust
// TRAP 1: Borrowing local variable into `thread::spawn` without `move`
let v = vec![1, 2, 3];
thread::spawn(|| println!("{v:?}")); // ERROR[E0373]: closure may outlive current function (add `move`)!

// TRAP 2: Using `val` after `tx.send(val)`
let s = String::from("hello");
tx.send(s).unwrap();
println!("{s}"); // ERROR[E0382]: borrow of moved value `s`!

// TRAP 3: Using `Rc<Mutex<T>>` across `thread::spawn`
let rc = Rc::new(Mutex::new(0));
thread::spawn(move || *rc.lock().unwrap() += 1); // ERROR[E0277]: `Rc<Mutex<i32>>` cannot be sent between threads (`!Send`)
```

## Exam Practice Questions

1. **Question:** How do `Rc<RefCell<T>>` and `Arc<Mutex<T>>` mirror each other architecturally, and why won't `Rc<Mutex<T>>` compile with `std::thread::spawn`?
<details><summary>Show Answer &amp; Explanation</summary>

Both pair a shared-ownership smart pointer (`Rc` / `Arc`) with an interior-mutability wrapper (`RefCell` / `Mutex`): single-threaded `Rc` + `RefCell` panics on borrow violations, whereas multi-threaded `Arc` + `Mutex` uses atomic refcounts and OS mutex locking. `Rc<Mutex<T>>` fails to compile in `thread::spawn` because `Rc<T>` updates its reference count non-atomically and explicitly marks `!Send` and `!Sync`, even when its inner `T` is a `Mutex`.

</details>

2. **Question:** Explain *why* calling `for msg in rx` can hang forever if the programmer accidentally leaves an unused `tx_clone` alive in the receiving thread, and name one failure mode that Rust's borrow checker still allows in `Mutex` code.
<details><summary>Show Answer &amp; Explanation</summary>

An `mpsc` receiver iterator closes and stops blocking only when **every** `Sender` handle (`tx`) has been dropped (dropped channel disconnect). Leaving one unused `tx` alive on the receiving thread keeps the channel open, causing `for msg in rx` to block indefinitely waiting for a message that will never arrive. This illustrates **deadlock** — along with lock-order inversion (Thread 1 locks `M1`->`M2` while Thread 2 locks `M2`->`M1`), which Rust's compiler does **not** prevent statically even though it guarantees absence of data races.

</details>
