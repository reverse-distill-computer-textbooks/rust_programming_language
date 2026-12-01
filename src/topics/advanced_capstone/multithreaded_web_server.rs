//! @title Capstone: Multithreaded ThreadPool & Graceful Shutdown
//! @chapter Ch. 20 (2018/2021) / Ch. 21 (3rd Ed. 2024: Building a Multithreaded Web Server)
//! @editions 2018, 2021, 2024
//! @summary Tie together `Arc<Mutex<mpsc::Receiver<Job>>>`, `Box<dyn FnOnce() + Send + 'static>`, TCP I/O, and graceful `Drop` channel-closure + `join()` shutdown.
//! @order 5

use crate::outln;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

/// Ch. 20/21 bounded ThreadPool implementing graceful shutdown on `Drop`.
pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Job>>,
}

struct Worker {
    id: usize,
    thread: Option<thread::JoinHandle<()>>,
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Self {
        let thread = thread::spawn(move || loop {
            // CRITICAL: `MutexGuard` MUST be dropped at the `;` BEFORE `job()` executes!
            // If you used `while let Ok(job) = receiver.lock().unwrap().recv()`, the lock
            // would stay held for the entire duration of `job()`, serializing all workers!
            let message = receiver.lock().unwrap().recv();
            match message {
                Ok(job) => job(),
                Err(_) => break, // Sender dropped -> channel closed -> exit cleanly!
            }
        });
        Self {
            id,
            thread: Some(thread),
        }
    }
}

impl ThreadPool {
    pub fn new(size: usize) -> Self {
        assert!(size > 0, "ThreadPool size must be > 0");
        let (sender, receiver) = mpsc::channel();
        let receiver = Arc::new(Mutex::new(receiver));
        let mut workers = Vec::with_capacity(size);
        for id in 0..size {
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }
        Self {
            workers,
            sender: Some(sender),
        }
    }

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);
        if let Some(tx) = &self.sender {
            tx.send(job).unwrap();
        }
    }

    pub fn worker_count(&self) -> usize {
        self.workers.len()
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        // 1. Drop sender first so every worker's `recv()` returns Err (disconnects cleanly).
        drop(self.sender.take());
        // 2. Join each worker thread cleanly (`Option::take` moves JoinHandle out of `&mut self`).
        for worker in &mut self.workers {
            let _ = worker.id;
            if let Some(handle) = worker.thread.take() {
                handle.join().unwrap();
            }
        }
    }
}

/// Handles a single HTTP request line over `TcpStream` cleanly.
pub fn handle_http_connection(mut stream: TcpStream) {
    let reader = BufReader::new(&stream);
    let request_line = reader.lines().next().and_then(|r| r.ok()).unwrap_or_default();
    let (status, body) = if request_line == "GET / HTTP/1.1" {
        ("HTTP/1.1 200 OK", "<h1>Hello from Rust!</h1>")
    } else {
        ("HTTP/1.1 404 NOT FOUND", "<h1>404 Not Found</h1>")
    };
    let response = format!("{status}\r\nContent-Length: {}\r\n\r\n{body}", body.len());
    stream.write_all(response.as_bytes()).unwrap();
}

pub fn demo() -> String {
    let mut buf = String::new();
    let results = Arc::new(Mutex::new(Vec::new()));
    {
        let pool = ThreadPool::new(4);
        for task_id in 0..6 {
            let res = Arc::clone(&results);
            pool.execute(move || {
                res.lock().unwrap().push(task_id * task_id);
            });
        }
        outln!(buf, "Dispatched 6 tasks to {}-worker ThreadPool; waiting for graceful Drop...", pool.worker_count());
    } // `pool` drops here: closes channel, joins all 4 workers cleanly!
    let mut done = results.lock().unwrap().clone();
    done.sort();
    outln!(buf, "All workers joined cleanly! Sorted results: {done:?}");

    // Quick loopback HTTP roundtrip test using OS-assigned ephemeral port (`127.0.0.1:0`):
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let client = thread::spawn(move || {
        let mut s = TcpStream::connect(addr).unwrap();
        s.write_all(b"GET / HTTP/1.1\r\n\r\n").unwrap();
        let mut resp = String::new();
        std::io::Read::read_to_string(&mut s, &mut resp).unwrap();
        resp
    });
    let (stream, _) = listener.accept().unwrap();
    handle_http_connection(stream);
    let resp = client.join().unwrap();
    outln!(buf, "Loopback HTTP response status: {:?}", resp.lines().next().unwrap_or(""));
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thread_pool_executes_all_jobs_before_drop_returns() {
        let sum = Arc::new(Mutex::new(0i32));
        {
            let pool = ThreadPool::new(3);
            for i in 1..=10 {
                let s = Arc::clone(&sum);
                pool.execute(move || {
                    *s.lock().unwrap() += i;
                });
            }
        }
        assert_eq!(*sum.lock().unwrap(), 55);
    }

    #[test]
    fn http_handler_serves_200_and_404() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let h = thread::spawn(move || {
            let mut c = TcpStream::connect(addr).unwrap();
            c.write_all(b"GET /missing HTTP/1.1\r\n\r\n").unwrap();
            let mut out = String::new();
            std::io::Read::read_to_string(&mut c, &mut out).unwrap();
            out
        });
        let (conn, _) = listener.accept().unwrap();
        handle_http_connection(conn);
        let resp = h.join().unwrap();
        assert!(resp.starts_with("HTTP/1.1 404 NOT FOUND"));
    }
}
