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

## 17.6 Futures, Tasks, and Threads

A future is a computation; a task is a scheduled unit managed by an executor; an OS thread is a system scheduling unit. Multiple tasks can share a thread and runtimes may distribute tasks across threads. Spawned futures may require Send and 'static depending on executor. CPU-bound jobs or blocking system calls should be moved to appropriate workers (e.g. spawn_blocking) when necessary. Dropping an ordinary pending future cancels its local progress but does not necessarily undo external side effects.

```rust,ignore
#[tokio::main]
async fn main() {
    let result = tokio::task::spawn_blocking(|| (1..=100).sum::<i32>()).await.unwrap();
    assert_eq!(result, 5050);
}
```

## Exam practice and answers

1. **Does an async fn execute when called?**

   **Answer:** Calling it constructs a future; polling drives it.

2. **Does join imply parallel execution?**

   **Answer:** No, it can overlap work on one task/thread.

3. **Why is Pin necessary for some futures?**

   **Answer:** Moving internal self-referential state could invalidate references.

4. **What is a waker?**

   **Answer:** A mechanism to notify the executor that a task may make progress.
