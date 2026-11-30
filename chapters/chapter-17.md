# 17. Fundamentals of Asynchronous Programming: Async, Await, Futures, and Streams

**Study goal:** explain the mechanisms, trace examples, and predict errors. Blocks marked `rust` are standalone; `rust,ignore` requires external setup or is a fragment.

## 17.1 Futures and the Async Syntax

An async fn returns a future: calling it constructs a computation rather than running its body to completion. .await suspends the current async computation until the awaited future is ready, allowing an executor to poll other work. A Future is lazy and requires polling; Rust does not ship a general-purpose async runtime in std. For runnable examples in this chapter create a Cargo 2024 project and run cargo add tokio --features full (and cargo add futures for stream examples).

```rust,ignore
#[tokio::main]
async fn main() {
    async fn answer() -> i32 { 42 }
    let pending = answer();
    assert_eq!(pending.await, 42);
}
```

**Why this feature exists.** Blocking I/O wastes an execution thread while a program waits for external events. A future represents a computation that can suspend and resume, while an executor drives it through polling. Rust's `async fn` syntax compiles into a state machine that stores the local state needed across suspension points. Calling the function normally constructs that future; awaiting it lets a surrounding asynchronous computation make progress as readiness changes.

**When to use it.** Use async functions for network services, many simultaneous sockets, timers, and other workloads dominated by waiting. Use straightforward synchronous code for small sequential programs and blocking APIs when concurrency is unnecessary. Pick an executor/runtime appropriate to the application; `std` defines the core future trait but does not supply a general-purpose async runtime. Remember that `.await` is a potential suspension point, not a guarantee of suspension, and that ordinary CPU-heavy computation still needs CPU time.

**How Rust compares with earlier languages.** JavaScript promises, Python coroutines and C# tasks offer related async syntax, with different execution and scheduling models. C++ coroutines also compile to resumable state machines. Rust's futures are generally lazy and poll-based; ownership, borrowing and lifetimes apply to data stored in the state machine across awaits. Rust permits lightweight async abstractions without embedding one mandatory executor in the language, at the cost of making runtime selection and some type constraints visible.

## 17.2 Applying Concurrency with Async

Awaiting two futures sequentially runs them one after the other. A join combinator polls them concurrently within one task; spawning creates independently scheduled tasks. Concurrency means overlapping progress; parallelism means executing simultaneously on different CPU cores. Async is useful for waiting on I/O without dedicating an OS thread per wait. Blocking operations inside async code can stall an executor worker.

![Polling futures](../images/async.svg)

```rust,ignore
#[tokio::main]
async fn main() {
    use std::time::Duration;
    async fn task(n: u32) -> u32 {
        tokio::time::sleep(Duration::from_millis(5)).await; n
    }
    let (a, b) = tokio::join!(task(3), task(4));
    assert_eq!(a + b, 7);
}
```

**Why this feature exists.** An async computation may spend much of its lifetime waiting, so multiple futures can make progress without needing one dedicated thread per operation. Sequential awaits express a dependency between operations. Concurrent composition, such as joining independent futures, allows the executor to poll whichever operations can progress. Concurrency concerns overlapping lifetimes of work; parallelism concerns simultaneous execution on multiple processing resources.

**When to use it.** Use sequential awaits when the next operation depends on the previous result. Use `join` for a small set of independent operations that should all complete, and task spawning when work needs independent scheduling and lifecycle management. Avoid creating unbounded work; apply concurrency limits when handling external services, queues or memory-heavy tasks. Move blocking operations to a suitable blocking pool or use async-compatible APIs. Measure before assuming async improves latency or throughput.

**How Rust compares with earlier languages.** Go's goroutines, Java's executors and virtual threads, and JavaScript's event loop all address concurrent waiting with different runtime strategies. Rust separates the future representation from the runtime, and compile-time ownership constraints influence how tasks share data. This supports efficient concurrency without requiring every task to be an OS thread. A joined pair of futures may execute on a single thread, so async alone is not a method for accelerating CPU-bound calculations.

## 17.3 Working With Any Number of Futures

A fixed-arity join handles a known set at compile time. For a collection of same-typed futures use join_all; FuturesUnordered supports yielding results as they become ready. Distinct async blocks have distinct anonymous types, so heterogeneous collections may need boxed pinned trait objects or a common wrapper. select chooses an available branch and may drop losing futures, so reason about cancellation safety. Bounded concurrency prevents exhausting sockets or memory.

```rust,ignore
#[tokio::main]
async fn main() {
    let jobs = (0..4).map(|n| async move { n * n });
    let values = futures::future::join_all(jobs).await;
    assert_eq!(values, vec![0, 1, 4, 9]);
}
```

**Why this feature exists.** A fixed-arity join is convenient when the number of operations is known in source code, but real services often discover work dynamically. Collections of futures and unordered completion mechanisms support varying numbers of operations. Each distinct async expression may have a different concrete state-machine type; boxing or wrapping them can erase that difference when a common representation is needed.

**When to use it.** Use `join_all` when a finite homogeneous collection should produce results in input order. Use `FuturesUnordered` or buffered stream adapters when results should be processed as they complete and concurrency needs to be bounded. Choose `select` or an equivalent when the first available event determines the next action. Consider what happens to losing or dropped futures: cancellation must not leave external actions or internal state inconsistent. Do not add a task for every possible job before imposing a resource limit.

**How Rust compares with earlier languages.** Promise combinators in JavaScript, Python asyncio utilities and Java completion frameworks offer similar composition patterns. Rust's concrete future types can allow allocation-free, statically dispatched composition, while heterogeneous future collections may require indirection or type erasure. The distinction is visible because future values have precise types and ownership relationships. This gives systems programmers control over overhead but requires more careful API design than uniformly managed task objects.

## 17.4 Streams: Futures in Sequence

A future eventually produces one output; a stream yields a sequence of asynchronous items and eventually ends. StreamExt provides adapters and next().await. Streams support incremental processing and backpressure instead of allocating every result in advance. A stream may need pinning before next can be used, depending on its Unpin implementation. Avoid assuming completion order when merging independent streams.

```rust,ignore
use futures::{stream, StreamExt};
#[tokio::main]
async fn main() {
    let mut s = stream::iter([2, 4, 6]);
    let mut total = 0;
    while let Some(n) = s.next().await { total += n; }
    assert_eq!(total, 12);
}
```

**Why this feature exists.** A future yields one final output, whereas a stream represents a potentially long sequence of asynchronously available values. This makes streams useful when results arrive over time, input cannot be loaded entirely into memory, or consumers should exert backpressure. The next item is itself an asynchronous operation, so a stream must preserve traversal state across suspension and termination.

**When to use it.** Use streams for socket messages, incremental file or database results, subscriptions and event sequences. Choose an ordinary iterator when items can be produced synchronously without waiting. Apply transformations lazily and avoid collecting an unbounded stream. Design termination and error propagation explicitly; a stream that yields `Result<T,E>` may need a policy for whether an error ends the sequence. Limit buffering when producers can outpace consumers.

**How Rust compares with earlier languages.** Python async generators, Java reactive streams, and C# asynchronous enumerables implement related ideas. Rust's stream ecosystem builds on futures and explicit item types, including borrowed or owned values and typed errors. Some streams require pinning before they can be advanced safely. The resulting abstractions support low-level control over buffering, ownership and allocation, but runtime behavior still depends on the chosen library and backpressure strategy.

## 17.5 A Closer Look at the Traits for Async

Future::poll takes Pin&lt;&mut Self&gt; and a Context containing a Waker, returning Poll::Ready(output) or Poll::Pending. If pending, the computation arranges to wake the task when progress may be possible. Pin restricts moving a pinned value when its type is not Unpin; this matters for state machines holding internal references across suspension. Waking requests another poll; it is not itself the result. Async functions compile into state machines storing live values across await points.

```rust
use std::{future::Future, pin::Pin, task::{Context, Poll}};
struct Immediate(u32);
impl Future for Immediate {
    type Output = u32;
    fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<u32> {
        Poll::Ready(self.0)
    }
}
fn main() { let _f = Immediate(7); }
```

**Why this feature exists.** The `Future` trait defines the contract between a computation and an executor. A poll either returns a completed output or reports that progress is pending; a waker provides a way to schedule another poll when progress may become possible. A suspended state machine may contain references whose validity depends on its storage location, motivating `Pin`. Pinning concerns movement through the pinned interface, not the ordinary lifetime of unrelated data.

**When to use it.** Most application developers should use async syntax and combinators rather than implement `Future` manually. Learn the poll contract when building runtimes, custom asynchronous primitives, protocol state machines or debugging stalled tasks. Use safe pinning APIs such as `Box::pin` and library-provided projection abstractions. A pending future must arrange appropriate wakeups; repeatedly returning pending without a wake source can stall execution, while indiscriminate waking can waste CPU. Respect the contract of not polling a completed future unless it explicitly supports that behavior.

**How Rust compares with earlier languages.** C++ coroutine handles and managed-runtime task abstractions also provide lower-level scheduling interfaces. Rust exposes a small trait-based polling boundary that can work with different executors and makes state-machine ownership explicit. Pinning is particularly important in a native language where values ordinarily can move and references are not automatically repaired by a managed runtime. It is not needed for every future, and ordinary application code can often rely on abstractions that handle it.

## 17.6 Futures, Tasks, and Threads

A future is a computation; a task is a scheduled unit managed by an executor; an OS thread is a system scheduling unit. Multiple tasks can share a thread and runtimes may distribute tasks across threads. Spawned futures may require Send and 'static depending on executor. CPU-bound jobs or blocking system calls should be moved to appropriate workers (e.g. spawn_blocking) when necessary. Dropping an ordinary pending future cancels its local progress but does not necessarily undo external side effects.

```rust,ignore
#[tokio::main]
async fn main() {
    let result = tokio::task::spawn_blocking(|| (1..=100).sum::<i32>()).await.unwrap();
    assert_eq!(result, 5050);
}
```

**Why this feature exists.** A future describes resumable work, a task is scheduled work owned by an executor, and a thread is a scheduling context provided by the operating system. These concepts are related but not interchangeable. An executor can multiplex many tasks on one thread or distribute them among several threads. As a result, asynchronous concurrency can scale waiting operations while retaining control over CPU-intensive and blocking workloads.

**When to use it.** Use async tasks for many independent I/O operations and threads or specialized pools for sustained CPU-heavy work. Use local tasks for futures that must remain on one thread and a multithread-capable spawn when the future meets its `Send` and lifetime bounds. Keep task handles or explicit supervision when completion and failures matter. Understand cancellation behavior before dropping handles or futures, and provide bounded shutdown for external operations. Avoid blocking the only executor thread with a synchronous wait.

**How Rust compares with earlier languages.** Some languages expose one dominant concurrency model, such as JavaScript's event loop, Go's runtime scheduler, or Java's threads and executors. Rust deliberately supports several runtime choices and both native threads and async tasks. Compile-time ownership and `Send` constraints remain relevant across suspension and thread migration, while the runtime determines actual scheduling. The choice offers flexibility for embedded, server and systems applications, but requires understanding the runtime's guarantees rather than attributing all behavior to the language.

## Exam practice and answers

1. **Does an async fn execute when called?**

   **Answer:** Calling it constructs a future; polling drives it.

2. **Does join imply parallel execution?**

   **Answer:** No, it can overlap work on one task/thread.

3. **Why is Pin necessary for some futures?**

   **Answer:** Moving internal self-referential state could invalidate references.

4. **What is a waker?**

   **Answer:** A mechanism to notify the executor that a task may make progress.
