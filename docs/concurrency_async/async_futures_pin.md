# Async, Await, Futures, Streams & Pin State Machines

*Covers Ch. 17 (New in 3rd Edition Official / Rust 2024: Fundamentals of Asynchronous Programming).*

## What It Is & Why It Exists

In OS-thread concurrency ([Ch. 16](#/threads_channels_mutex)), waiting on 10,000 network sockets requires 10,000 OS thread stacks (~megabytes of RAM each) and kernel context switches. **Asynchronous programming** achieves massive I/O concurrency on one or a few OS threads via **cooperative multitasking**: tasks yield voluntarily at **`.await` points** while an **async runtime/executor** runs other ready tasks cleanly!

## Formal Concepts & Core Traits (Tested in Rust 2024 Courses!)

### 1. The `Future` Trait (Lazy Pull-Based State Machine!)
Unlike JS `Promise`s (eagerly started on creation), a Rust `Future` **does nothing until polled by an executor!**
```rust
pub trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
pub enum Poll<T> { Ready(T), Pending }
```
An `async fn foo() -> T` compiles into an anonymous **`enum` state machine**:
- Each `.await` point becomes a state variant saving local variables needed across the suspension.
- When `poll()` hits a not-yet-ready I/O operation, it registers the `Waker` (from `cx`) and returns `Poll::Pending`, freeing the CPU thread immediately!

```diagram
   Initial State ──poll()──▶ Waiting on .await ──(returns Poll::Pending; runtime pauses task)
                                   │
                            Waker fires later!
                                   ▼
                              poll() resumes ──▶ Final State ──▶ Poll::Ready(Output)
```

### 2. Why `Pin<P>` & `Unpin` Exist (Self-Referential Structs!)
Suppose inside an `async fn` you write:
```rust
let buf = [1, 2, 3];
let slice = &buf[0..2]; // `slice` points INTO `buf` inside the SAME future struct!
some_io().await;        // `buf` and `slice` BOTH live inside the generated Future state struct!
use_slice(slice);
```
If the caller moved that future struct to another stack/heap address in memory while suspended at `.await`, `slice`'s raw pointer would still point to the **old stale stack address** — a catastrophic dangling pointer!

- **`Pin<Box<F>>` / `pin!(f)` invariant:** Once pinned, a **`!Unpin`** future can **never be moved in memory** before it is dropped (safe methods only hand out `Pin<&mut F>`, forbidding `mem::swap` or moving out!).
- **`Unpin` marker trait:** Ordinary types (`i32`, `String`, non-self-referential structs) implement `Unpin` automatically, meaning pinning them imposes *no* restriction; `async` blocks implement `!Unpin` because they may contain self-references across `.await` points!

### 3. Streams & Async Concurrency Primitives
- **`join!(f1, f2)` vs sequential `f1.await; f2.await;`:** Sequential awaiting runs one after another; `join` polls both futures concurrently on the same task until **both** finish.
- **`select` / racing futures:** Polls both concurrently and returns as soon as the **first** future completes, dropping/canceling the loser!
- **Yielding control:** Cooperative tasks running long CPU loops must call `yield_now().await` so other tasks aren't starved (no kernel preemption!).
- **`Stream` trait (`next().await`):** The async analogue of `Iterator` — yields `Option<Self::Item>` asynchronously (`poll_next`), supporting combinators (`map`, `filter`, `timeout`, `merge`).
- **Async vs Threads Rule of Thumb:** Use **`async`** for high-concurrency **I/O-bound** work (tens of thousands of sockets/timers); use **threads** (`thread::spawn`, thread pools) for **CPU-bound** parallel computation!

## Worked Walkthrough (`async_futures_pin.rs`)

In [the source module](#/async_futures_pin?tab=source):
1. `CountdownFuture` implements `std::future::Future` directly with `fn poll(mut self: Pin<&mut Self>, ...)`, returning `Poll::Pending` twice and `Poll::Ready(("finished", trace))` on the third poll.
2. `block_on_cooperative(fut)` uses `std::pin::pin!(fut)` (stack pinning!) + `Waker::noop()` (stabilized in std!) to poll any future in a tight cooperative loop without external crates like `tokio`.
3. `run_async_block_sum(19, 23)` passes a genuine compiler-generated `async move { ... .await }` state machine directly into `block_on_cooperative`, printing `42`.

## Common Exam Pitfalls ("Will It Compile?" / Runtime Bugs)

```rust
// TRAP 1: Forgetting `.await` on an `async fn`
async fn compute() -> i32 { 42 }
let res = compute(); // res is an UNPOLLED `impl Future<Output = i32>`, NOT `i32`! (`#[must_use]` warns)

// TRAP 2: Moving a `!Unpin` Future or holding `std::sync::MutexGuard` across `.await`
// Holding a blocking `std::sync::Mutex` lock across `.await` blocks the ENTIRE OS worker thread
// and risks deadlocking the async executor! Drop locks before `.await` or use an async-aware Mutex.

// TRAP 3: Blocking CPU work or `thread::sleep` inside an async task
// Starves all other concurrent tasks sharing that single executor thread!
```

## Exam Practice Questions

1. **Question:** Explain *two* fundamental differences between calling a Rust `async fn` and calling a JavaScript `async function`, and explain why `Pin` is required by `Future::poll`.
<details><summary>Show Answer &amp; Explanation</summary>

1. **Laziness vs Eagerness:** Calling a JS `async function` begins executing immediately up to its first `await`. Calling a Rust `async fn` merely constructs an unstarted state-machine `Future` value that executes **zero instructions** until polled by a runtime/executor.
2. **Heap Allocation vs Zero-Cost State Machine:** Rust compiles the `async fn` into an inline stack-sized `enum` state machine storing suspended locals without mandatory per-call heap allocation or GC.
3. **Why `Pin` is required:** When local variables live inside that state machine and one local borrows another (`&local`) across an `.await` point, the future becomes **self-referential (`!Unpin`)**. `Pin<&mut Self>` prevents callers from moving the struct in memory after polling begins, ensuring internal self-pointers cannot become dangling pointers.

</details>

2. **Question:** When should an architect prefer OS threads (`std::thread::spawn`) over `async`/`await`, and what happens if an async task calls `std::thread::sleep` instead of an async sleep?
<details><summary>Show Answer &amp; Explanation</summary>

Prefer **OS threads** for **CPU-bound** parallel workloads (number crunching, video encoding, parallel sorting) where preemptive OS scheduling keeps cores busy without manual yield points. Calling blocking `std::thread::sleep` inside an `async` task freezes the underlying OS executor thread cooperatively shared by potentially thousands of other ready futures, stalling throughput across the whole task pool.

</details>
