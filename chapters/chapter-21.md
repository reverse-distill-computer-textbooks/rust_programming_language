# 21. Final Project: Building a Multithreaded Web Server

**Study goal:** explain the mechanisms, trace examples, and predict errors. Blocks marked `rust` are standalone; `rust,ignore` requires external setup or is a fragment.

## 21.1 Building a Single-Threaded Web Server

A server binds a TCP listener to an address, accepts connections, reads bytes and writes responses. TCP is a byte stream, not a message protocol; one read need not contain an entire HTTP request. HTTP requires a valid request line, headers, a blank line and appropriate body handling. A teaching server should bind to localhost, limit input size and set timeouts; do not deploy it publicly as a production HTTP implementation. The following pure response builder isolates protocol formatting for tests. Content-Length is the body length in bytes.

```rust
fn response(body: &str) -> String {
    format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body)
}
fn main() {
    let r = response("hello");
    assert!(r.contains("Content-Length: 5\r\n"));
    assert!(r.ends_with("\r\n\r\nhello"));
}
```

**Why this feature exists.** A minimal web server reveals the relationship between language abstractions and the operating system. A TCP listener owns a socket, accepts connections, reads a byte stream, and writes protocol responses. HTTP is a convention layered on top of TCP, so the server must explicitly understand request boundaries, methods, headers and bodies. Beginning with a serial implementation isolates protocol and I/O correctness before introducing concurrent execution.

**When to use it.** Build a tiny serial server for learning sockets, resource ownership, parsing, and response construction. Use a mature HTTP implementation for real network services, including proper parsing, limits, timeouts, security updates and protocol handling. Keep protocol formatting and routing testable independently of network I/O. Choose sequential handling only when concurrency is unnecessary or when the exercise intentionally demonstrates blocking behavior. Do not treat the example as a production server.

**How Rust compares with earlier languages.** C socket programming exposes similar system primitives with manual descriptor and buffer management. Java and Python provide higher-level networking and managed runtime abstractions. Rust's standard networking interfaces wrap native resources in owned types with deterministic cleanup and typed I/O errors, while retaining the ability to work directly with byte buffers. This makes the example a useful demonstration of native systems programming without requiring unsafe operations.

## 21.2 From Single-Threaded to Multithreaded Server

A serial accept/handle loop delays other clients behind a slow request. Creating unlimited OS threads per client risks resource exhaustion. A bounded worker pool uses a fixed number of workers and a queue; clients are accepted by the main thread, tasks transferred to workers. With std mpsc, a shared receiver can be protected by Arc&lt;Mutex&lt;Receiver&lt;Job&gt;&gt;&gt;; release its lock before executing a job. Bounded queues create backpressure and worker panics require a policy. This demo submits pure jobs rather than live sockets.

![Bounded worker pool](../images/thread-pool.svg)

```rust
use std::{sync::{mpsc, Arc, Mutex}, thread};
type Job = Box<dyn FnOnce() + Send + 'static>;
fn main() {
    let (tx, rx) = mpsc::sync_channel::<Job>(4);
    let rx = Arc::new(Mutex::new(rx));
    let workers: Vec<_> = (0..2).map(|_| {
        let rx = Arc::clone(&rx);
        thread::spawn(move || loop {
            let job = { rx.lock().unwrap().recv() };
            match job { Ok(job) => job(), Err(_) => break }
        })
    }).collect();
    let (out, results) = mpsc::channel();
    for n in 0..4 {
        let out = out.clone();
        tx.send(Box::new(move || { out.send(n * n).unwrap(); })).ok().unwrap();
    }
    drop(tx); drop(out);
    for w in workers { w.join().unwrap(); }
    assert_eq!(results.iter().sum::<i32>(), 14);
}
```

**Why this feature exists.** A serial server cannot start handling the next connection while a slow current request blocks its only worker. A thread per connection can improve concurrency but may consume too many OS resources. A fixed worker pool bounds the number of workers and transfers queued jobs to them. Dynamic callable jobs allow different operations to share one queue, while `Send` and lifetime constraints express which captured data can safely cross the worker boundary.

**When to use it.** Use a thread pool for bounded parallel processing of independent jobs, especially when work is synchronous or CPU-intensive. Use a bounded queue when accepting unlimited work could exhaust memory, and define a policy for full queues, timeouts and failures. Release the receiver lock before running the job to allow multiple workers to execute independently. Consider an async runtime for large numbers of mostly waiting network connections, and use an established executor instead of a teaching pool for production.

**How Rust compares with earlier languages.** C++ and Java have executor and thread-pool implementations, and other languages use actor systems or async runtimes. Rust illustrates how a worker pool can combine ordinary ownership, channels, mutex guards, trait objects and `Send` bounds rather than relying on an untyped shared job representation. It can reject invalid cross-thread captures at compile time. It cannot automatically ensure throughput, fairness, correct shutdown, or resistance to overloaded inputs.

## 21.3 Graceful Shutdown and Cleanup

A worker pool must stop accepting new work, close its job sender(s), drain queued jobs according to its policy, and join workers. Otherwise workers can wait forever on recv. A Drop implementation can take an Option&lt;Sender&lt;Job&gt;&gt; and drop it before draining JoinHandles. Do not join while still holding a live sender or a lock needed by workers. Decide how to handle panics and long-running jobs; graceful shutdown cannot guarantee completion of unbounded work. Add socket timeouts and cancellation mechanisms in real services.

```rust
use std::{sync::mpsc, thread};
fn main() {
    let (tx, rx) = mpsc::channel::<u32>();
    let worker = thread::spawn(move || rx.iter().sum::<u32>());
    tx.send(2).unwrap(); tx.send(3).unwrap();
    drop(tx); // close before joining
    assert_eq!(worker.join().unwrap(), 5);
}
```

**Why this feature exists.** A concurrent program owns not only its data but also its ongoing work and communication channels. Dropping a worker handle is not the same as waiting for the worker to finish; a worker blocked on receiving jobs needs a condition that ends its loop. Closing the job channel and joining workers in the right order makes shutdown a resource-lifecycle protocol rather than a collection of unrelated cleanup calls.

**When to use it.** Define when new work stops being accepted, whether queued jobs drain or cancel, and how long shutdown may wait. Drop all relevant senders before joining workers that wait on the receiver. Keep locks out of blocking join paths when workers may need them. Use `Option::take` to move a resource out of a field safely when implementing cleanup. Offer an explicit shutdown method when failures, deadlines or results must be reported; use `Drop` for appropriate fallback cleanup. Test shutdown with idle workers, queued work, worker failures and retained handles.

**How Rust compares with earlier languages.** RAII in C++ and scoped resource management in other languages provide related cleanup techniques. Rust's ownership system makes sender and handle lifecycles explicit, and its compiler can prevent using many consumed resources afterward. However, it cannot prove that arbitrary workers terminate or that a shutdown protocol is deadlock-free. This final chapter demonstrates the boundary between memory safety and higher-level concurrent correctness: both require engineering, but Rust eliminates many resource misuse patterns before the program runs.

## Exam practice and answers

1. **Why not use one thread for every incoming connection?**

   **Answer:** Unbounded threads can exhaust resources.

2. **Why release the receiver lock before executing a job?**

   **Answer:** Otherwise jobs serialize behind that lock.

3. **What ordering prevents shutdown deadlock?**

   **Answer:** Drop all job senders, then join workers.

4. **Is one TCP read equal to one HTTP request?**

   **Answer:** No; TCP is a stream and framing is the application protocol's responsibility.
