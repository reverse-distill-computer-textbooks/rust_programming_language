//! @title Async, Await, Futures, Streams & Pin State Machines
//! @chapter Ch. 17 (3rd Edition: Fundamentals of Asynchronous Programming)
//! @editions 2024
//! @summary Understand cooperative `Future::poll` state machines, `select` vs `join`, Streams, why self-referential futures require `Pin`, and write a std-only executor.
//! @order 3

use crate::outln;
use std::future::Future;
use std::pin::{pin, Pin};
use std::task::{Context, Poll, Waker};

/// Hand-written `Future` countdown illustrating what an `async fn` desugars into:
/// a finite state machine polled cleanly until `Poll::Ready`.
pub struct CountdownFuture {
    pub remaining: u32,
    pub trace: Vec<&'static str>,
}

impl Future for CountdownFuture {
    type Output = (&'static str, Vec<&'static str>);

    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.remaining > 0 {
            self.remaining -= 1;
            self.trace.push("Poll::Pending");
            Poll::Pending
        } else {
            self.trace.push("Poll::Ready");
            let log = std::mem::take(&mut self.trace);
            Poll::Ready(("finished", log))
        }
    }
}

/// Drives any `Future` to completion synchronously using `Waker::noop()` (Rust 1.85+ std!)
/// to show how an async runtime loop executes futures without OS thread context switches.
pub fn block_on_cooperative<F: Future>(fut: F) -> (F::Output, usize) {
    let mut fut = pin!(fut); // Stacks & pins `fut` cleanly (`Pin<&mut F>`)!
    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);
    let mut polls = 0usize;

    loop {
        polls += 1;
        if let Poll::Ready(val) = fut.as_mut().poll(&mut cx) {
            return (val, polls);
        }
    }
}

/// Polls an `async` block directly (compiled into an anonymous state machine by rustc).
pub fn run_async_block_sum(a: i32, b: i32) -> i32 {
    let ready_a = core::future::ready(a);
    let ready_b = core::future::ready(b);
    let fut = async move { ready_a.await + ready_b.await };
    block_on_cooperative(fut).0
}

pub fn demo() -> String {
    let mut buf = String::new();
    let cd = CountdownFuture {
        remaining: 2,
        trace: Vec::new(),
    };
    let ((status, trace), polls) = block_on_cooperative(cd);
    outln!(buf, "CountdownFuture completed in {polls} polls: status={status}, trace={trace:?}");
    outln!(buf, "async {{ ... .await }} block via std executor: 19 + 23 = {}", run_async_block_sum(19, 23));
    outln!(buf, "Key Pin invariant: moving a self-referential `!Unpin` Future in memory would dangle internal pointers across `.await` yield points.");
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_future_polls_until_ready() {
        let cd = CountdownFuture {
            remaining: 3,
            trace: Vec::new(),
        };
        let ((res, trace), polls) = block_on_cooperative(cd);
        assert_eq!(res, "finished");
        assert_eq!(polls, 4);
        assert_eq!(trace, vec!["Poll::Pending", "Poll::Pending", "Poll::Pending", "Poll::Ready"]);
    }

    #[test]
    fn async_await_state_machine_evaluates_correctly() {
        assert_eq!(run_async_block_sum(15, 27), 42);
    }
}
