//! @title Fearless Concurrency: Threads, mpsc Channels & Arc<Mutex<T>>
//! @chapter Ch. 16.1–16.3 (Threads, Message Passing, and Shared-State Concurrency)
//! @editions 2018, 2021, 2024
//! @summary Spawn OS threads with `move` closures, transfer ownership safely over `mpsc` channels, share mutable state via `Arc<Mutex<T>>`, and avoid deadlocks.
//! @order 1

use crate::outln;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

/// Demonstrates Ch. 16.2 multiple-producer single-consumer (`mpsc`) ownership transfer across threads.
pub fn collect_from_two_producers() -> Vec<String> {
    let (tx1, rx) = mpsc::channel();
    let tx2 = tx1.clone();

    let h1 = thread::spawn(move || {
        for msg in ["alpha-1", "alpha-2"] {
            tx1.send(msg.to_string()).unwrap();
        }
    });
    let h2 = thread::spawn(move || {
        for msg in ["beta-1", "beta-2"] {
            tx2.send(msg.to_string()).unwrap();
        }
    });

    h1.join().unwrap();
    h2.join().unwrap();
    // Both `tx1` and `tx2` moved into threads and dropped -> `rx` iterator terminates cleanly!
    let mut received: Vec<String> = rx.into_iter().collect();
    received.sort();
    received
}

/// Demonstrates Ch. 16.3 shared-state concurrency with `Arc<Mutex<i32>>` across 10 worker threads.
pub fn parallel_increment(num_threads: usize, per_thread: i32) -> i32 {
    let counter = Arc::new(Mutex::new(0i32));
    let mut handles = Vec::with_capacity(num_threads);

    for _ in 0..num_threads {
        let c = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            let mut guard = c.lock().unwrap();
            *guard += per_thread;
        })); // `MutexGuard` auto-unlocks in `Drop` at the end of the closure!
    }

    for h in handles {
        h.join().unwrap();
    }
    let final_val = *counter.lock().unwrap();
    final_val
}

pub fn demo() -> String {
    let mut buf = String::new();
    let msgs = collect_from_two_producers();
    outln!(buf, "mpsc two producers sorted messages: {msgs:?}");
    let sum = parallel_increment(10, 5);
    outln!(buf, "Arc<Mutex<i32>> across 10 threads (+5 each) = {sum}");
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mpsc_receives_all_messages_from_cloned_senders() {
        assert_eq!(
            collect_from_two_producers(),
            vec!["alpha-1", "alpha-2", "beta-1", "beta-2"]
        );
    }

    #[test]
    fn arc_mutex_updates_deterministically_without_data_races() {
        assert_eq!(parallel_increment(10, 1), 10);
        assert_eq!(parallel_increment(8, 25), 200);
    }
}
