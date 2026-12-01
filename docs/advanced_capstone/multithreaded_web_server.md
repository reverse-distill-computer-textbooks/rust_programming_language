# Capstone: Multithreaded ThreadPool & Graceful Shutdown

*Covers Ch. 20 (2018 / 2021 Editions) and Ch. 21 (3rd Ed. Official / 2024: Building a Multithreaded Web Server).*

## What It Is & Why It Exists

Spawning a brand-new OS thread (`thread::spawn`) for every incoming HTTP request leaves a server wide open to **Denial-of-Service (DoS)** memory/CPU exhaustion under traffic spikes. The textbook's final capstone integrates nearly every Rust chapter into a bounded **`ThreadPool`** + HTTP TCP server:

- **Ownership & RAII (`Drop`)** cleanly close channels and join all worker threads on shutdown.
- **Closures + Trait Objects (`Box<dyn FnOnce() + Send + 'static>`)** represent heterogeneous one-shot tasks.
- **Message Passing + Shared-State (`Arc<Mutex<mpsc::Receiver<Job>>>`)** safely distribute one queue across `N` competing workers!

## Architectural Blueprint

```diagram
  Main Thread (`ThreadPool`)
    │
    ├─ tx: Option<mpsc::Sender<Job>> ─────(Job = Box<dyn FnOnce() + Send + 'static>)
    │                                              │
    └─ Shared Arc<Mutex<mpsc::Receiver<Job>>> ◀────┴── Workers 0..N loop:
                                                         1. Lock mutex briefly
                                                         2. `.recv()` one Job
                                                         3. **DROP MutexGuard BEFORE calling job()!**
```

### Why Three Critical Design Details Show Up on Exams

1. **Exact `Job` Signature:**
   `type Job = Box<dyn FnOnce() + Send + 'static>;`
   - `FnOnce()`: each queued request closure executes once (unlike `FnMut`/`Fn`).
   - `Send`: queued closures cross from the main thread into a worker thread.
   - `'static`: the worker thread could run longer than the caller stack frame submitting `pool.execute(...)`.
   - `Box<dyn ...>`: lets one `mpsc` channel queue arbitrary distinct closures (`type` erasure).

2. **THE CLASSIC LOCK-HOLDING BUG (`let job = ...;` vs `while let`!):**
   Compare these two lines inside `Worker`:
   ```rust
   // BUGGY: `MutexGuard` is a temporary inside `while let` condition,
   // so the Mutex stays LOCKED for the ENTIRE body `{ job(); }`! Workers serialize 1-by-1!
   while let Ok(job) = receiver.lock().unwrap().recv() {
       job();
   }

   // CORRECT: Temporaries on the RHS of `let` drop at `;` BEFORE `job()` runs!
   loop {
       let message = receiver.lock().unwrap().recv();
       match message { Ok(job) => job(), Err(_) => break }
   }
   ```
   Remembering Rust's temporary lifetime rule (`while let` keeps expression temporaries alive across the loop body, whereas `let x = ...;` drops temporaries at `;`) is a classic systems-programming exam question!

3. **Two-Phase Graceful Shutdown in `Drop` (`sender.take()` + `worker.thread.take()`):**
   - Step 1: **`drop(self.sender.take())`** closes the `mpsc` channel FIRST so idle workers waiting inside `.recv()` wake up with `Err(RecvError)` and exit their loop! (If you called `thread.join()` *before* closing `sender`, `drop` would **deadlock forever** waiting on workers blocked in `recv()`!)
   - Step 2: **`if let Some(handle) = worker.thread.take()`** moves `JoinHandle<()>` out of `&mut self` (you can't move directly out of `&mut Vec<Worker>`, hence `Option::take()`!) and calls `handle.join().unwrap()`.

## Worked Walkthrough (`multithreaded_web_server.rs`)

In [the source module](#/multithreaded_web_server?tab=source):
1. `ThreadPool::new(4)` wraps a single `mpsc::Receiver<Job>` inside `Arc<Mutex<...>>` shared by 4 `Worker` threads.
2. `Worker::new` acquires `receiver.lock().unwrap().recv()` into `let message`, ensuring the `MutexGuard` drops *before* executing `job()`.
3. `Drop for ThreadPool` drops `self.sender.take()` first, then joins every worker thread safely.
4. `demo()` verifies both concurrent `ThreadPool` completion and a real loopback `TcpListener::bind("127.0.0.1:0")` HTTP 200 / 404 exchange!

## Exam Practice Questions

1. **Question:** In `ThreadPool`'s `Worker` loop, why does replacing `let job = receiver.lock().unwrap().recv().unwrap(); job();` with `while let Ok(job) = receiver.lock().unwrap().recv() { job(); }` destroy parallelism?
<details><summary>Show Answer &amp; Explanation</summary>

In Rust, temporary values created inside the condition of a `while let` or `if let` remain alive across the **entire loop/branch body**! Consequently `MutexGuard<'_, Receiver<Job>>` would stay locked while `job()` runs, blocking all other worker threads from calling `.recv()` and reducing the pool to single-threaded execution. Binding to a `let` statement drops the `MutexGuard` temporary immediately at the semicolon `;` before `job()` runs.

</details>

2. **Question:** Why does `ThreadPool::drop(&mut self)` store `sender: Option<Sender<Job>>` and `thread: Option<JoinHandle<()>>`, and why must `drop(self.sender.take())` execute *before* the `handle.join()` loop?
<details><summary>Show Answer &amp; Explanation</summary>

`Drop::drop(&mut self)` only receives a mutable reference `&mut self`, so you cannot move owned values out of fields directly. Wrapping them in `Option` allows `.take()`, which moves the `Sender` or `JoinHandle` out while leaving `None` behind. Dropping `sender` first disconnects the channel so every worker's blocking `.recv()` returns `Err` and exits its loop; joining threads first while `sender` stayed open would deadlock immediately.

</details>
