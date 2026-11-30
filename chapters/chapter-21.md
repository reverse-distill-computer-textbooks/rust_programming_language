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

## Exam practice and answers

1. **Why not use one thread for every incoming connection?**

   **Answer:** Unbounded threads can exhaust resources.

2. **Why release the receiver lock before executing a job?**

   **Answer:** Otherwise jobs serialize behind that lock.

3. **What ordering prevents shutdown deadlock?**

   **Answer:** Drop all job senders, then join workers.

4. **Is one TCP read equal to one HTTP request?**

   **Answer:** No; TCP is a stream and framing is the application protocol's responsibility.
