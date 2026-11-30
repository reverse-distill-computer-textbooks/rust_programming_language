# 16. Fearless Concurrency

**Study goal:** explain the mechanisms, trace examples, and predict errors. Blocks marked `rust` are standalone; `rust,ignore` requires external setup or is a fragment.

## 16.1 Using Threads to Run Code Simultaneously

thread::spawn runs a closure on a new OS thread and returns a JoinHandle. join waits for completion and reports a panic as Err. Scheduling order is not guaranteed; sleeping is not a synchronization guarantee. move transfers captured values into the closure, satisfying the spawned thread's required lifetime for owned data. Scoped threads can borrow data from the surrounding scope because all scoped workers join before it ends.

```rust
use std::thread;
fn main() {
    let data = vec![2, 3, 4];
    let handle = thread::spawn(move || data.into_iter().sum::<i32>());
    assert_eq!(handle.join().unwrap(), 9);
    let local = [4, 5];
    thread::scope(|s| { s.spawn(|| assert_eq!(local[0], 4)); });
}
```

**Why this feature exists.** Threads provide independent execution contexts that can make progress concurrently and may run in parallel on different cores. Starting a thread with an owned closure avoids borrowing temporary local data that might disappear before the new thread finishes. Scoped threads offer a useful alternative: their lifetime is bounded by a scope that guarantees completion before borrowed data can be destroyed. Joining communicates both completion and the possibility that the thread panicked.

**When to use it.** Use threads for CPU-bound parallel work, independent blocking tasks, or simple background workers with a clear lifecycle. Use scoped threads when workers can borrow disjoint input regions and finish before the caller returns. Use a pool instead of creating one OS thread per tiny operation or connection. Do not infer execution order from source order, and avoid sleeps as synchronization. Handle join failures according to application requirements.

**How Rust compares with earlier languages.** C and C++ thread APIs permit concurrency but leave many lifetime and data-race obligations to the programmer. Java provides managed threads and extensive concurrency libraries; Python threads can be useful for I/O, with CPU parallelism depending on its runtime and build. Rust adds static `Send` and lifetime requirements to thread boundaries, rejecting many invalid transfers before execution. This does not make scheduling deterministic, guarantee fairness, or prevent logical races.

## 16.2 Transfer Data Between Threads with Message Passing

A channel transfers values from producers to consumers. std::sync::mpsc is multi-producer, single-consumer; Sender can be cloned, Receiver cannot. send moves its payload and returns a Result. recv blocks until a value arrives or all senders are gone; try_recv does not block. Iterating over the receiver finishes after all senders are dropped and queued values received. A bounded sync_channel adds backpressure.

![Channel communication](../images/concurrency.svg)

```rust
use std::{sync::mpsc, thread};
fn main() {
    let (tx, rx) = mpsc::channel();
    let worker = thread::spawn(move || { tx.send(String::from("done")).unwrap(); });
    assert_eq!(rx.recv().unwrap(), "done");
    worker.join().unwrap();
}
```

**Why this feature exists.** Message passing lets workers communicate by transferring values instead of directly modifying shared data. Ownership transfer provides a simple model: the sender relinquishes a non-Copy payload and the receiver becomes responsible for it. Channel closure communicates when no additional messages can arrive. A bounded channel can additionally impose backpressure so producers cannot grow an unbounded queue indefinitely.

**When to use it.** Use channels for pipelines, producer-consumer designs, worker pools, and independent subsystems that exchange commands or results. Choose a bounded channel when resource use must be limited, and an unbounded one only when production and consumption rates are understood. Define shutdown ownership carefully so receivers do not wait forever on an accidentally retained sender. Use `try_recv`, timeouts, or async channels when blocking is incompatible with the surrounding execution model.

**How Rust compares with earlier languages.** Go popularized channel-oriented concurrency, and actor systems such as Erlang use message passing extensively. C++ and Java also support queues and message-oriented libraries. Rust's distinctive contribution is that channel APIs can enforce transfer of owned data and restrict cross-thread values through `Send`. Copying or sharing a payload remains possible when its type permits it, but the ownership implications are expressed in the API instead of relying entirely on programmer convention.

## 16.3 Shared-State Concurrency

Mutex&lt;T&gt; protects access through a lock guard that unlocks on drop. Arc&lt;T&gt; provides thread-safe reference counting for shared ownership; it does not by itself make mutation safe. Arc&lt;Mutex&lt;T&gt;&gt; is a common combination. Avoid holding locks across unnecessary work, and acquire multiple locks in a consistent order to reduce deadlocks. A panic while holding a standard mutex can poison it. Safe Rust prevents data races, not all races or deadlocks.

```rust
use std::{sync::{Arc, Mutex}, thread};
fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut jobs = vec![];
    for _ in 0..4 {
        let c = Arc::clone(&counter);
        jobs.push(thread::spawn(move || *c.lock().unwrap() += 1));
    }
    for job in jobs { job.join().unwrap(); }
    assert_eq!(*counter.lock().unwrap(), 4);
}
```

**Why this feature exists.** Some concurrent algorithms must coordinate access to common state, such as a counter, cache, or table. `Arc` makes ownership of the allocation shareable, but does not make arbitrary mutation safe. A mutex provides exclusive access through a guard, and dropping the guard releases the lock. Separating shared lifetime from shared mutation explains why these abstractions are often combined rather than replaced by one universal pointer type.

**When to use it.** Use a mutex for related fields whose invariant must be updated together. Use `RwLock` only when concurrent reads have a demonstrated benefit and its scheduling trade-offs fit the workload. Consider atomics for simple independent operations with well-understood ordering; do not replace a complex invariant with several unrelated atomic updates. Minimize lock scope, establish a consistent lock-acquisition order, and do not hold a synchronous mutex across a long await or I/O operation. Channels may be simpler when one worker can own all mutable state.

**How Rust compares with earlier languages.** C and C++ mutexes can enforce synchronization when used correctly, and RAII lock guards already exist in C++. Java offers synchronized blocks and concurrent collections. Rust connects the guard's lifetime and access permissions to the protected value, making ordinary unsynchronized shared mutation difficult to express in safe code. Static data-race freedom is narrower than overall correctness: deadlocks, starvation, lost logical updates across transactions, and performance bottlenecks are still possible.

## 16.4 Extensible Concurrency with Send and Sync

Send means a value can safely transfer ownership to another thread. Sync means shared references can safely transfer between threads (T is Sync exactly when &T is Send). These unsafe marker traits are normally derived automatically from components. Rc is neither; Arc's traits depend on its payload. RefCell is not Sync because runtime borrow state is not synchronized. A Mutex can provide safe sharing when its payload meets required bounds. Incorrect manual implementations of these traits can introduce undefined behavior.

```rust
fn assert_send<T: Send>() {}
fn assert_sync<T: Sync>() {}
fn main() {
    assert_send::<String>();
    assert_sync::<String>();
    assert_sync::<std::sync::Mutex<Vec<i32>>>();
    // assert_send::<std::rc::Rc<i32>>(); // fails
}
```

**Why this feature exists.** A concurrency library must know whether a value may safely move to another thread and whether shared references may be accessed concurrently. `Send` and `Sync` encode these properties as marker traits. Because they are normally inferred from the component types, a newly composed structure often inherits the appropriate guarantees automatically. Unsafe manual implementations require the implementer to uphold the contract for all safe callers.

**When to use it.** Use `Send` bounds when ownership crosses thread boundaries and `Sync` bounds when a value is shared by reference across threads. Let the compiler infer these properties for ordinary data types. If a type is rejected, inspect its fields and ownership relationships: replace `Rc` with `Arc` only if the payload is appropriate for sharing, or keep the value confined to its owning thread. Implement these traits manually only for carefully audited low-level abstractions with a sound synchronization or ownership argument.

**How Rust compares with earlier languages.** Most mainstream languages have some form of thread-safe APIs or annotations, but C++ and Java commonly allow references to be passed across threads even when their use is unsafe or logically unsynchronized. Rust puts transfer and sharing constraints directly into generic type bounds. Similar ideas exist in capability-oriented and ownership-type research. The practical distinction is that generic libraries can require these properties at compile time without needing to know each user's concrete type.

## Exam practice and answers

1. **Does Arc&lt;T&gt; make every T thread-safe?**

   **Answer:** No; T must satisfy relevant Send/Sync bounds and mutation still needs coordination.

2. **Why join workers?**

   **Answer:** To wait for completion and observe panics/results.

3. **Does memory safety guarantee freedom from deadlocks?**

   **Answer:** No.

4. **Why does receiver iteration never terminate if a sender remains alive?**

   **Answer:** The channel could still receive more messages.
