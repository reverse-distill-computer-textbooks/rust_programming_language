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

## Exam practice and answers

1. **Does Arc&lt;T&gt; make every T thread-safe?**

   **Answer:** No; T must satisfy relevant Send/Sync bounds and mutation still needs coordination.

2. **Why join workers?**

   **Answer:** To wait for completion and observe panics/results.

3. **Does memory safety guarantee freedom from deadlocks?**

   **Answer:** No.

4. **Why does receiver iteration never terminate if a sender remains alive?**

   **Answer:** The channel could still receive more messages.
